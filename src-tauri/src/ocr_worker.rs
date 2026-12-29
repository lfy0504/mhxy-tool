//! Run Windows OCR in a short-lived helper process.
//!
//! Windows OCR is a native WinRT dependency that varies between machines. Running it inside
//! the Tauri process means a native failure can terminate the whole window. The helper uses
//! the same executable and returns one JSON response; the parent turns any child crash or
//! panic into a normal UI error instead of letting it take down the app.

use std::ffi::OsString;
#[cfg(windows)]
use std::os::windows::process::CommandExt;
use std::process::{Command, Stdio};

use serde::{Deserialize, Serialize};

use crate::models::OcrRecognition;

const WORKER_FLAG: &str = "--ocr-worker";
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct WorkerResponse {
    result: Option<OcrRecognition>,
    error: Option<String>,
}

/// True only in the short-lived helper process started by [`recognize_screenshot`] or
/// [`recognize_clipboard`]. It must run before Tauri initializes any window.
pub fn run_if_requested() -> bool {
    let args: Vec<OsString> = std::env::args_os().collect();
    if args.get(1).and_then(|arg| arg.to_str()) != Some(WORKER_FLAG) {
        return false;
    }

    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| execute(&args[2..])))
        .unwrap_or_else(|payload| {
            Err(format!(
                "OCR 组件内部错误：{}",
                panic_message(payload.as_ref())
            ))
        });
    let response = match outcome {
        Ok(result) => WorkerResponse {
            result: Some(result),
            error: None,
        },
        Err(error) => WorkerResponse {
            result: None,
            error: Some(error),
        },
    };

    // stdout is reserved for this one JSON object; diagnostics, if any, go to stderr.
    match serde_json::to_string(&response) {
        Ok(json) => println!("{json}"),
        Err(error) => eprintln!("OCR 组件无法序列化结果：{error}"),
    }
    true
}

fn execute(args: &[OsString]) -> Result<OcrRecognition, String> {
    let mode = args
        .first()
        .and_then(|arg| arg.to_str())
        .unwrap_or_default();
    match mode {
        "screenshot" => {
            let kind = args
                .get(1)
                .and_then(|arg| arg.to_str())
                .ok_or_else(|| "OCR 组件缺少截图类型。".to_string())?;
            let path = args
                .get(2)
                .and_then(|arg| arg.to_str())
                .ok_or_else(|| "OCR 组件缺少截图路径。".to_string())?;
            crate::ocr::recognize_screenshot(path, kind)
        }
        "clipboard" => {
            let kind = args
                .get(1)
                .and_then(|arg| arg.to_str())
                .filter(|value| !value.is_empty());
            crate::clipboard::recognize_clipboard(kind)
        }
        _ => Err("OCR 组件收到未知请求。".into()),
    }
}

pub fn recognize_screenshot(path: &str, kind: &str) -> Result<OcrRecognition, String> {
    run_child(&["screenshot", kind, path])
}

pub fn recognize_clipboard(kind: Option<&str>) -> Result<OcrRecognition, String> {
    run_child(&["clipboard", kind.unwrap_or_default()])
}

fn run_child(args: &[&str]) -> Result<OcrRecognition, String> {
    let executable =
        std::env::current_exe().map_err(|error| format!("无法定位截图识别组件：{error}"))?;
    let mut command = Command::new(executable);
    command
        .arg(WORKER_FLAG)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    command.creation_flags(CREATE_NO_WINDOW);
    let output = command
        .output()
        .map_err(|error| format!("无法启动截图识别组件：{error}"))?;
    parse_child_output(
        output.status.success(),
        output.status.code(),
        &output.stdout,
        &output.stderr,
    )
}

fn parse_child_output(
    success: bool,
    exit_code: Option<i32>,
    stdout: &[u8],
    stderr: &[u8],
) -> Result<OcrRecognition, String> {
    let stderr_text = String::from_utf8_lossy(stderr);
    if success {
        let stdout_text = String::from_utf8_lossy(stdout);
        if let Ok(response) = serde_json::from_str::<WorkerResponse>(stdout_text.trim()) {
            if let Some(result) = response.result {
                return Ok(result);
            }
            if let Some(error) = response.error {
                return Err(error);
            }
        }
        return Err(with_detail(
            "截图识别组件没有返回可用的结果，应用已拦截异常。".into(),
            &stderr_text,
        ));
    }

    let exit = exit_code
        .map(|code| format!("0x{:08X}", code as u32))
        .unwrap_or_else(|| "未知".into());
    Err(with_detail(
        format!(
            "截图识别组件异常退出（退出码 {exit}），应用已拦截异常，角色数据没有受影响。请确认系统为 Windows 10/11 x64，并已安装简体中文 OCR 语言包后重试。"
        ),
        &stderr_text,
    ))
}

fn with_detail(mut message: String, detail: &str) -> String {
    let detail = detail.split_whitespace().collect::<Vec<_>>().join(" ");
    if detail.is_empty() {
        return message;
    }
    let clipped: String = detail.chars().take(300).collect();
    message.push_str(" 详情：");
    message.push_str(&clipped);
    message
}

fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    if let Some(message) = payload.downcast_ref::<&str>() {
        (*message).to_string()
    } else if let Some(message) = payload.downcast_ref::<String>() {
        message.clone()
    } else {
        "未知 panic".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::BagRecognition;

    fn sample() -> OcrRecognition {
        OcrRecognition::Bag(BagRecognition {
            reserve: 65_999,
            cash: 1_185_607,
            avatar: None,
            warnings: vec![],
        })
    }

    #[test]
    fn reads_successful_worker_response() {
        let response = WorkerResponse {
            result: Some(sample()),
            error: None,
        };
        let stdout = serde_json::to_vec(&response).unwrap();
        assert_eq!(
            parse_child_output(true, Some(0), &stdout, b""),
            Ok(sample())
        );
    }

    #[test]
    fn passes_worker_error_through_without_restarting_ocr() {
        let response = WorkerResponse {
            result: None,
            error: Some(
                "Windows 未安装“简体中文”OCR 语言包。请在 设置 → 时间和语言 → 语言和区域 中为中文启用 OCR 后重试。"
                    .into(),
            ),
        };
        let stdout = serde_json::to_vec(&response).unwrap();
        let error = parse_child_output(true, Some(0), &stdout, b"").unwrap_err();
        assert!(error.contains("Windows 未安装“简体中文”OCR 语言包"));
        assert!(error.contains("设置"));
    }

    #[test]
    fn turns_a_crashed_worker_into_a_readable_error() {
        let error =
            parse_child_output(false, Some(-1073741819), b"", b"native failure").unwrap_err();
        assert!(error.contains("异常退出"));
        assert!(error.contains("C0000005"));
        assert!(error.contains("应用已拦截异常"));
        assert!(error.contains("native failure"));
    }

    #[test]
    fn rejects_an_unusable_worker_response() {
        let error =
            parse_child_output(true, Some(0), b"not JSON", b"unexpected stderr").unwrap_err();
        assert!(error.contains("没有返回可用的结果"));
        assert!(error.contains("unexpected stderr"));
    }
}
