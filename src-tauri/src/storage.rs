use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use crate::models::{now_millis, AppData, Character, DATA_VERSION};

/// A small JSON-file store owned by the Rust backend.
///
/// Every mutation works on a clone first, writes the clone to disk, and only then swaps it into
/// memory. A failed write therefore never leaves the UI and the file out of sync.
pub struct PersistentStore {
    path: PathBuf,
    data: Mutex<AppData>,
}

impl PersistentStore {
    pub fn load(path: PathBuf) -> Result<Self, String> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|error| format!("无法创建数据目录：{error}"))?;
        }
        let data = match fs::read_to_string(&path) {
            Ok(text) => match serde_json::from_str::<AppData>(&text) {
                Ok(mut parsed) => {
                    if parsed.version < DATA_VERSION {
                        // Before name locks existed we cannot know which stored names came from
                        // manual edits or from an early OCR pass. Preserve every existing name
                        // during migration; a newly created blank character stays OCR-managed.
                        for character in &mut parsed.characters {
                            let name = character.name.trim();
                            if !name.is_empty() && name != "新角色" {
                                character.name_manually_edited = true;
                            }
                        }
                    }
                    parsed.version = DATA_VERSION;
                    if let Some(selected) = parsed.selected_id.as_deref() {
                        if !parsed
                            .characters
                            .iter()
                            .any(|character| character.id == selected)
                        {
                            parsed.selected_id = parsed
                                .characters
                                .first()
                                .map(|character| character.id.clone());
                        }
                    } else {
                        parsed.selected_id = parsed
                            .characters
                            .first()
                            .map(|character| character.id.clone());
                    }
                    parsed
                }
                Err(error) => {
                    // Keep a copy for manual recovery instead of silently discarding unreadable data.
                    let corrupt =
                        path.with_file_name(format!("data.corrupt-{}.json", now_millis()));
                    let _ = fs::copy(&path, &corrupt);
                    eprintln!(
                        "data.json could not be parsed ({error}); kept a copy at {}",
                        corrupt.display()
                    );
                    AppData::default()
                }
            },
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => AppData::default(),
            Err(error) => return Err(format!("无法读取本地角色数据：{error}")),
        };
        Ok(Self {
            path,
            data: Mutex::new(data),
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn snapshot(&self) -> Result<AppData, String> {
        Ok(self.lock()?.clone())
    }

    fn lock(&self) -> Result<std::sync::MutexGuard<'_, AppData>, String> {
        self.data
            .lock()
            .map_err(|_| "本地数据状态异常，请重启应用".to_string())
    }

    fn commit(&self, next: AppData) -> Result<AppData, String> {
        persist(&self.path, &next)?;
        *self.lock()? = next.clone();
        Ok(next)
    }

    pub fn add_character(&self) -> Result<AppData, String> {
        let mut next = self.snapshot()?;
        let character = Character::new(now_millis());
        let id = character.id.clone();
        next.characters.push(character);
        next.selected_id = Some(id);
        self.commit(next)
    }

    pub fn add_demo_character(&self) -> Result<AppData, String> {
        let mut next = self.snapshot()?;
        let character = Character::demo(now_millis());
        let id = character.id.clone();
        next.characters.push(character);
        next.selected_id = Some(id);
        self.commit(next)
    }

    pub fn delete_character(&self, id: &str) -> Result<AppData, String> {
        let mut next = self.snapshot()?;
        let before = next.characters.len();
        next.characters.retain(|character| character.id != id);
        if next.characters.len() == before {
            return Err("没有找到要删除的角色".into());
        }
        if next.selected_id.as_deref() == Some(id) {
            next.selected_id = next
                .characters
                .first()
                .map(|character| character.id.clone());
        }
        self.commit(next)
    }

    pub fn select_character(&self, id: &str) -> Result<AppData, String> {
        let mut next = self.snapshot()?;
        if !next.characters.iter().any(|character| character.id == id) {
            return Err("没有找到要切换的角色".into());
        }
        next.selected_id = Some(id.to_string());
        self.commit(next)
    }

    pub fn save_character(&self, mut character: Character) -> Result<AppData, String> {
        let mut next = self.snapshot()?;
        let index = next
            .characters
            .iter()
            .position(|item| item.id == character.id)
            .ok_or_else(|| "角色不存在，可能已被删除".to_string())?;
        character.normalize();
        next.characters[index] = character;
        next.selected_id = Some(next.characters[index].id.clone());
        self.commit(next)
    }
}

fn persist(path: &Path, data: &AppData) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| format!("无法创建数据目录：{error}"))?;
    }
    let json = serde_json::to_string_pretty(data)
        .map_err(|error| format!("无法序列化本地数据：{error}"))?;
    let temp = path.with_extension("json.tmp");
    fs::write(&temp, json).map_err(|error| format!("无法写入本地数据：{error}"))?;
    // `copy` overwrites an existing file on Windows (rename does not), then the temp copy is removed.
    fs::copy(&temp, path).map_err(|error| format!("无法保存本地数据：{error}"))?;
    let _ = fs::remove_file(&temp);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_store(name: &str) -> PersistentStore {
        let dir = std::env::temp_dir().join(format!(
            "mhxy-growth-ledger-test-{name}-{}",
            uuid::Uuid::new_v4()
        ));
        PersistentStore::load(dir.join("data.json")).unwrap()
    }

    #[test]
    fn characters_survive_a_reload_and_keep_separate_data() {
        let store = temp_store("reload");
        let first = store.add_character().unwrap();
        let first_id = first.selected_id.clone().unwrap();
        let second = store.add_demo_character().unwrap();
        let second_id = second.selected_id.clone().unwrap();
        assert_ne!(first_id, second_id);
        assert_eq!(second.characters.len(), 2);

        let path = store.path().to_path_buf();
        drop(store);
        let reloaded = PersistentStore::load(path).unwrap();
        let data = reloaded.snapshot().unwrap();
        assert_eq!(data.characters.len(), 2);
        assert_eq!(data.selected_id.as_deref(), Some(second_id.as_str()));
        let demo = data
            .characters
            .iter()
            .find(|character| character.id == second_id)
            .unwrap();
        assert_eq!(demo.name, "天天开心く");
        assert_eq!(demo.level, 55);
        assert_eq!(demo.skills.len(), 7);
        let blank = data
            .characters
            .iter()
            .find(|character| character.id == first_id)
            .unwrap();
        assert_eq!(blank.name, "新角色");
    }

    #[test]
    fn avatar_survives_save_and_invalid_values_are_dropped() {
        let store = temp_store("avatar");
        let added = store.add_character().unwrap();
        let id = added.selected_id.unwrap();
        let mut character = added.characters.into_iter().next().unwrap();
        assert!(character.avatar.is_empty());

        character.avatar = "data:image/png;base64,iVBORw0KGgo=".into();
        let saved = store.save_character(character.clone()).unwrap();
        let path = store.path().to_path_buf();
        drop(store);
        let reloaded = PersistentStore::load(path).unwrap();
        let data = reloaded.snapshot().unwrap();
        let kept = data.characters.iter().find(|item| item.id == id).unwrap();
        assert_eq!(kept.avatar, "data:image/png;base64,iVBORw0KGgo=");
        assert_eq!(saved.characters[0].avatar, kept.avatar);

        character.avatar = "https://example.com/a.png".into();
        let cleared = reloaded.save_character(character).unwrap();
        assert!(cleared.characters[0].avatar.is_empty());
    }

    #[test]
    fn selection_and_deletion_work_across_multiple_characters() {
        let store = temp_store("selection");
        let first = store.add_character().unwrap();
        let first_id = first.selected_id.unwrap();
        let second = store.add_demo_character().unwrap();
        let second_id = second.selected_id.unwrap();

        let switched = store.select_character(&first_id).unwrap();
        assert_eq!(switched.selected_id.as_deref(), Some(first_id.as_str()));

        let after_delete = store.delete_character(&first_id).unwrap();
        assert_eq!(after_delete.characters.len(), 1);
        assert_eq!(
            after_delete.selected_id.as_deref(),
            Some(second_id.as_str())
        );
        assert!(store.delete_character(&first_id).is_err());
    }

    #[test]
    fn saving_normalizes_fields_and_updates_the_right_character_only() {
        let store = temp_store("save");
        let first = store.add_character().unwrap();
        let first_id = first.selected_id.unwrap();
        let second = store.add_demo_character().unwrap();
        let second_id = second.selected_id.unwrap();

        let mut edited = store
            .snapshot()
            .unwrap()
            .characters
            .into_iter()
            .find(|character| character.id == first_id)
            .unwrap();
        edited.name = "  小号  ".into();
        edited.level = 500;
        edited.skills.truncate(2);
        let data = store.save_character(edited).unwrap();
        let changed = data
            .characters
            .iter()
            .find(|character| character.id == first_id)
            .unwrap();
        assert_eq!(changed.name, "小号");
        assert_eq!(changed.level, 175);
        assert_eq!(changed.skills.len(), 7);
        let untouched = data
            .characters
            .iter()
            .find(|character| character.id == second_id)
            .unwrap();
        assert_eq!(untouched.name, "天天开心く");
    }

    #[test]
    fn legacy_names_are_preserved_after_the_manual_name_lock_migration() {
        let store = temp_store("manual-name-migration");
        let path = store.path().to_path_buf();
        drop(store);

        let mut named = Character::demo(1);
        named.name = "手改过的角色".into();
        let blank = Character::new(2);
        let legacy = AppData {
            version: 1,
            selected_id: Some(named.id.clone()),
            characters: vec![named, blank],
            ..Default::default()
        };

        // A v1 file predates the flag, so neither character has the field at all.
        let mut json = serde_json::to_value(&legacy).unwrap();
        for character in json["characters"].as_array_mut().unwrap() {
            character
                .as_object_mut()
                .unwrap()
                .remove("nameManuallyEdited");
        }
        fs::write(&path, serde_json::to_string(&json).unwrap()).unwrap();

        let loaded = PersistentStore::load(path).unwrap().snapshot().unwrap();
        assert_eq!(loaded.version, DATA_VERSION);
        assert_eq!(loaded.characters.len(), 2);
        assert_eq!(loaded.characters[0].name, "手改过的角色");
        assert!(loaded.characters[0].name_manually_edited);
        // The placeholder name is not a real manual name, so OCR may still fill it.
        assert_eq!(loaded.characters[1].name, "新角色");
        assert!(!loaded.characters[1].name_manually_edited);
    }

    #[test]
    fn manual_name_lock_survives_save_and_reload() {
        let store = temp_store("manual-name-roundtrip");
        let added = store.add_demo_character().unwrap();
        let id = added.selected_id.unwrap();
        let mut edited = added.characters.into_iter().next().unwrap();
        assert!(!edited.name_manually_edited);

        edited.name = "我自己取的名字".into();
        edited.name_manually_edited = true;
        let saved = store.save_character(edited).unwrap();
        assert!(saved.characters[0].name_manually_edited);
        assert_eq!(saved.characters[0].name, "我自己取的名字");
        let path = store.path().to_path_buf();
        drop(store);

        let loaded = PersistentStore::load(path).unwrap().snapshot().unwrap();
        let character = loaded
            .characters
            .iter()
            .find(|character| character.id == id)
            .unwrap();
        assert!(character.name_manually_edited);
        assert_eq!(character.name, "我自己取的名字");
    }
}
