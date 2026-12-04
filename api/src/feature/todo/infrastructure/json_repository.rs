use std::{collections::BTreeMap, path::{Path, PathBuf}, sync::Arc};

use async_trait::async_trait;
use tokio::{fs, sync::Mutex};

use crate::feature::todo::{
    domain::Todo,
    repository::{TodoCommandRepository, TodoQueryRepository},
};

type Database = BTreeMap<String, Vec<Todo>>;
type SharedLock = Arc<Mutex<()>>;

pub struct JsonTodoQueryRepository {
    path: PathBuf,
    lock: SharedLock,
}

pub struct JsonTodoCommandRepository {
    path: PathBuf,
    lock: SharedLock,
}

impl JsonTodoQueryRepository {
    pub fn new(path: PathBuf, lock: SharedLock) -> Self { Self { path, lock } }
}

impl JsonTodoCommandRepository {
    pub fn new(path: PathBuf, lock: SharedLock) -> Self { Self { path, lock } }
}

async fn read_database(path: &Path) -> Result<Database, String> {
    match fs::read(path).await {
        Ok(bytes) => serde_json::from_slice(&bytes).map_err(|error| format!("invalid JSON database: {error}")),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Database::new()),
        Err(error) => Err(format!("cannot read {}: {error}", path.display())),
    }
}

async fn write_database(path: &Path, database: &Database) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).await.map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    }
    let bytes = serde_json::to_vec_pretty(database).map_err(|error| error.to_string())?;
    let mut temporary = path.as_os_str().to_os_string();
    temporary.push(".tmp");
    let temporary = PathBuf::from(temporary);
    fs::write(&temporary, bytes).await.map_err(|error| format!("cannot write {}: {error}", temporary.display()))?;
    fs::rename(&temporary, path).await.map_err(|error| format!("cannot replace {}: {error}", path.display()))
}

#[async_trait]
impl TodoQueryRepository for JsonTodoQueryRepository {
    async fn list_names(&self) -> Result<Vec<String>, String> {
        let _guard = self.lock.lock().await;
        Ok(read_database(&self.path).await?.into_keys().collect())
    }

    async fn todos(&self, name: &str) -> Result<Vec<Todo>, String> {
        let _guard = self.lock.lock().await;
        Ok(read_database(&self.path).await?.remove(name).unwrap_or_default())
    }
}

#[async_trait]
impl TodoCommandRepository for JsonTodoCommandRepository {
    async fn create_list(&self, name: String) -> Result<(), String> {
        let _guard = self.lock.lock().await;
        let mut database = read_database(&self.path).await?;
        database.entry(name).or_default();
        write_database(&self.path, &database).await
    }

    async fn add(&self, name: &str, todo: Todo) -> Result<(), String> {
        let _guard = self.lock.lock().await;
        let mut database = read_database(&self.path).await?;
        database.entry(name.to_owned()).or_default().push(todo);
        write_database(&self.path, &database).await
    }

    async fn set_completed(&self, name: &str, index: usize, completed: bool) -> Result<bool, String> {
        let _guard = self.lock.lock().await;
        let mut database = read_database(&self.path).await?;
        let Some(todo) = database.get_mut(name).and_then(|todos| todos.get_mut(index)) else { return Ok(false) };
        todo.set_completed(completed);
        write_database(&self.path, &database).await?;
        Ok(true)
    }

    async fn delete(&self, name: &str, index: usize) -> Result<bool, String> {
        let _guard = self.lock.lock().await;
        let mut database = read_database(&self.path).await?;
        let Some(todos) = database.get_mut(name) else { return Ok(false) };
        if index >= todos.len() { return Ok(false); }
        todos.remove(index);
        write_database(&self.path, &database).await?;
        Ok(true)
    }
}
