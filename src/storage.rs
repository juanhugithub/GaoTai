use crate::models::{ActiveTab, FileTreeNode, NodeSourceKind, NodeType, PersistedTreeKind};
use rusqlite::{params, Connection, OptionalExtension, Transaction};
use std::path::{Path, PathBuf};

pub struct Storage {
    db_path: PathBuf,
}

pub struct PersistedState {
    pub favorites: Vec<FileTreeNode>,
    pub templates: Vec<FileTreeNode>,
    pub preview: Vec<FileTreeNode>,
    pub last_imported_xmind_name: Option<String>,
    pub active_tab: ActiveTab,
}

#[derive(Debug)]
pub enum StorageError {
    Io(std::io::Error),
    Sql(rusqlite::Error),
}

impl std::fmt::Display for StorageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StorageError::Io(error) => write!(f, "{}", error),
            StorageError::Sql(error) => write!(f, "{}", error),
        }
    }
}

impl std::error::Error for StorageError {}

impl From<std::io::Error> for StorageError {
    fn from(value: std::io::Error) -> Self {
        StorageError::Io(value)
    }
}

impl From<rusqlite::Error> for StorageError {
    fn from(value: rusqlite::Error) -> Self {
        StorageError::Sql(value)
    }
}

impl Storage {
    pub fn new() -> Result<Self, StorageError> {
        let mut base = dirs::data_local_dir().unwrap_or_else(std::env::temp_dir);
        base.push("GaoTaiWorkspace");
        std::fs::create_dir_all(&base)?;
        let db_path = base.join("workspace.db");
        Self::new_at(db_path)
    }

    pub fn new_at(db_path: PathBuf) -> Result<Self, StorageError> {
        let storage = Self { db_path };
        storage.initialize()?;
        Ok(storage)
    }

    pub fn db_path(&self) -> &Path {
        &self.db_path
    }

    fn connect(&self) -> Result<Connection, StorageError> {
        Ok(Connection::open(&self.db_path)?)
    }

    fn initialize(&self) -> Result<(), StorageError> {
        let connection = self.connect()?;
        connection.execute_batch(
            "
            PRAGMA foreign_keys = ON;

            CREATE TABLE IF NOT EXISTS tree_nodes (
                id                INTEGER PRIMARY KEY AUTOINCREMENT,
                tree_kind         TEXT NOT NULL,
                parent_id         INTEGER,
                logical_id        TEXT NOT NULL,
                name              TEXT NOT NULL,
                node_type         TEXT NOT NULL,
                node_path         TEXT NOT NULL,
                file_path         TEXT,
                is_open           INTEGER NOT NULL,
                is_favorite       INTEGER NOT NULL,
                is_virtual        INTEGER NOT NULL,
                is_template       INTEGER NOT NULL,
                source_kind       TEXT NOT NULL,
                sort_order        INTEGER NOT NULL,
                source_ids_json   TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS app_meta (
                key   TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );
            ",
        )?;
        Ok(())
    }

    pub fn load_state(&self) -> Result<Option<PersistedState>, StorageError> {
        let connection = self.connect()?;
        let favorites = self.load_tree(&connection, PersistedTreeKind::Favorites)?;
        let templates = self.load_tree(&connection, PersistedTreeKind::Templates)?;
        let preview = self.load_tree(&connection, PersistedTreeKind::Preview)?;

        let has_any_tree = !(favorites.is_empty() && templates.is_empty() && preview.is_empty());
        if !has_any_tree {
            return Ok(None);
        }

        let last_imported_xmind_name = connection
            .query_row(
                "SELECT value FROM app_meta WHERE key = 'last_imported_xmind_name'",
                [],
                |row| row.get::<_, String>(0),
            )
            .optional()?;

        let active_tab_raw = connection
            .query_row(
                "SELECT value FROM app_meta WHERE key = 'active_tab'",
                [],
                |row| row.get::<_, String>(0),
            )
            .optional()?;

        let active_tab = match active_tab_raw.as_deref() {
            Some("dashboard") => ActiveTab::Dashboard,
            Some("todo") => ActiveTab::Todo,
            _ => ActiveTab::Workspace,
        };

        Ok(Some(PersistedState {
            favorites,
            templates,
            preview,
            last_imported_xmind_name,
            active_tab,
        }))
    }

    pub fn save_state(
        &self,
        favorites: &[FileTreeNode],
        templates: &[FileTreeNode],
        preview: &[FileTreeNode],
        active_tab: ActiveTab,
        last_imported_xmind_name: Option<&str>,
    ) -> Result<(), StorageError> {
        let mut connection = self.connect()?;
        let transaction = connection.transaction()?;

        self.replace_tree(&transaction, PersistedTreeKind::Favorites, favorites)?;
        self.replace_tree(&transaction, PersistedTreeKind::Templates, templates)?;
        self.replace_tree(&transaction, PersistedTreeKind::Preview, preview)?;

        let tab_value = match active_tab {
            ActiveTab::Workspace => "workspace",
            ActiveTab::Dashboard => "dashboard",
            ActiveTab::Todo => "todo",
        };

        transaction.execute(
            "INSERT INTO app_meta(key, value) VALUES('active_tab', ?1)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![tab_value],
        )?;

        transaction.execute(
            "INSERT INTO app_meta(key, value) VALUES('last_imported_xmind_name', ?1)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![last_imported_xmind_name.unwrap_or("")],
        )?;

        transaction.commit()?;
        Ok(())
    }

    fn load_tree(
        &self,
        connection: &Connection,
        tree_kind: PersistedTreeKind,
    ) -> Result<Vec<FileTreeNode>, StorageError> {
        let mut statement = connection.prepare(
            "
            SELECT
                id, parent_id, logical_id, name, node_type, node_path, file_path,
                is_open, is_favorite, is_virtual, is_template, source_kind, sort_order, source_ids_json
            FROM tree_nodes
            WHERE tree_kind = ?1
            ORDER BY sort_order ASC, id ASC
            ",
        )?;

        let mut rows = statement.query(params![tree_kind_key(tree_kind)])?;
        let mut flat_nodes = Vec::new();
        while let Some(row) = rows.next()? {
            let node_type_raw: String = row.get(4)?;
            let source_kind_raw: String = row.get(11)?;
            let source_ids_json: String = row.get(13)?;
            let source_ids =
                serde_json::from_str::<Vec<String>>(&source_ids_json).unwrap_or_default();

            flat_nodes.push(StoredNode {
                persisted_id: row.get(0)?,
                parent_id: row.get(1)?,
                logical_id: row.get(2)?,
                name: row.get(3)?,
                node_type: if node_type_raw == "folder" {
                    NodeType::Folder
                } else {
                    NodeType::File
                },
                node_path: row.get(5)?,
                file_path: row.get::<_, Option<String>>(6)?.map(PathBuf::from),
                is_open: row.get::<_, i64>(7)? != 0,
                is_favorite: row.get::<_, i64>(8)? != 0,
                is_virtual: row.get::<_, i64>(9)? != 0,
                is_template: row.get::<_, i64>(10)? != 0,
                source_kind: parse_source_kind(&source_kind_raw),
                sort_order: row.get::<_, i32>(12)?,
                source_ids,
            });
        }

        Ok(rebuild_tree(flat_nodes))
    }

    fn replace_tree(
        &self,
        transaction: &Transaction<'_>,
        tree_kind: PersistedTreeKind,
        nodes: &[FileTreeNode],
    ) -> Result<(), StorageError> {
        transaction.execute(
            "DELETE FROM tree_nodes WHERE tree_kind = ?1",
            params![tree_kind_key(tree_kind)],
        )?;

        let mut order = 0_i32;
        for node in nodes {
            self.insert_node_recursive(transaction, tree_kind, None, node, &mut order)?;
        }
        Ok(())
    }

    fn insert_node_recursive(
        &self,
        transaction: &Transaction<'_>,
        tree_kind: PersistedTreeKind,
        parent_id: Option<i64>,
        node: &FileTreeNode,
        order: &mut i32,
    ) -> Result<i64, StorageError> {
        let source_ids_json =
            serde_json::to_string(&node.source_ids).unwrap_or_else(|_| "[]".to_owned());
        transaction.execute(
            "
            INSERT INTO tree_nodes (
                tree_kind, parent_id, logical_id, name, node_type, node_path, file_path,
                is_open, is_favorite, is_virtual, is_template, source_kind, sort_order, source_ids_json
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)
            ",
            params![
                tree_kind_key(tree_kind),
                parent_id,
                node.id,
                node.name,
                if node.node_type == NodeType::Folder { "folder" } else { "file" },
                node.path,
                node.file_path.as_ref().map(|value| value.to_string_lossy().to_string()),
                bool_to_i64(node.is_open),
                bool_to_i64(node.is_favorite),
                bool_to_i64(node.is_virtual),
                bool_to_i64(node.is_template),
                source_kind_key(node.source_kind),
                *order,
                source_ids_json,
            ],
        )?;
        let inserted_id = transaction.last_insert_rowid();
        *order += 1;

        for child in &node.children {
            self.insert_node_recursive(transaction, tree_kind, Some(inserted_id), child, order)?;
        }

        Ok(inserted_id)
    }
}

#[derive(Clone)]
struct StoredNode {
    persisted_id: i64,
    parent_id: Option<i64>,
    logical_id: String,
    name: String,
    node_type: NodeType,
    node_path: String,
    file_path: Option<PathBuf>,
    is_open: bool,
    is_favorite: bool,
    is_virtual: bool,
    is_template: bool,
    source_kind: NodeSourceKind,
    sort_order: i32,
    source_ids: Vec<String>,
}

fn rebuild_tree(mut flat_nodes: Vec<StoredNode>) -> Vec<FileTreeNode> {
    flat_nodes.sort_by_key(|node| node.sort_order);
    build_children(None, &flat_nodes)
}

fn build_children(parent_id: Option<i64>, flat_nodes: &[StoredNode]) -> Vec<FileTreeNode> {
    flat_nodes
        .iter()
        .filter(|node| node.parent_id == parent_id)
        .map(|node| FileTreeNode {
            id: node.logical_id.clone(),
            persisted_id: Some(node.persisted_id),
            parent_persisted_id: node.parent_id,
            name: node.name.clone(),
            node_type: node.node_type,
            path: node.node_path.clone(),
            file_path: node.file_path.clone(),
            is_open: node.is_open,
            is_favorite: node.is_favorite,
            is_virtual: node.is_virtual,
            is_template: node.is_template,
            source_kind: node.source_kind,
            sort_order: node.sort_order,
            source_ids: node.source_ids.clone(),
            children: build_children(Some(node.persisted_id), flat_nodes),
        })
        .collect()
}

fn tree_kind_key(kind: PersistedTreeKind) -> &'static str {
    match kind {
        PersistedTreeKind::Favorites => "favorites",
        PersistedTreeKind::Templates => "templates",
        PersistedTreeKind::Preview => "preview",
    }
}

fn source_kind_key(kind: NodeSourceKind) -> &'static str {
    match kind {
        NodeSourceKind::LocalFs => "local_fs",
        NodeSourceKind::XMind => "xmind",
        NodeSourceKind::Markdown => "markdown",
        NodeSourceKind::Template => "template",
        NodeSourceKind::Favorite => "favorite",
        NodeSourceKind::Virtual => "virtual",
        NodeSourceKind::Sample => "sample",
    }
}

fn parse_source_kind(value: &str) -> NodeSourceKind {
    match value {
        "local_fs" => NodeSourceKind::LocalFs,
        "xmind" => NodeSourceKind::XMind,
        "markdown" => NodeSourceKind::Markdown,
        "template" => NodeSourceKind::Template,
        "favorite" => NodeSourceKind::Favorite,
        "virtual" => NodeSourceKind::Virtual,
        _ => NodeSourceKind::Sample,
    }
}

fn bool_to_i64(value: bool) -> i64 {
    if value {
        1
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::NodeSourceKind;
    use tempfile::tempdir;

    #[test]
    fn rebuild_tree_preserves_parent_child_relationships() {
        let flat_nodes = vec![
            StoredNode {
                persisted_id: 1,
                parent_id: None,
                logical_id: "root".to_owned(),
                name: "root".to_owned(),
                node_type: NodeType::Folder,
                node_path: "root".to_owned(),
                file_path: None,
                is_open: true,
                is_favorite: false,
                is_virtual: false,
                is_template: false,
                source_kind: NodeSourceKind::Sample,
                sort_order: 0,
                source_ids: vec!["root".to_owned()],
            },
            StoredNode {
                persisted_id: 2,
                parent_id: Some(1),
                logical_id: "child".to_owned(),
                name: "child".to_owned(),
                node_type: NodeType::File,
                node_path: "root/child".to_owned(),
                file_path: None,
                is_open: false,
                is_favorite: false,
                is_virtual: false,
                is_template: false,
                source_kind: NodeSourceKind::Sample,
                sort_order: 1,
                source_ids: vec!["child".to_owned()],
            },
        ];

        let tree = rebuild_tree(flat_nodes);
        assert_eq!(tree.len(), 1);
        assert_eq!(tree[0].children.len(), 1);
        assert_eq!(tree[0].children[0].name, "child");
    }

    #[test]
    fn sqlite_round_trip_preserves_saved_state() {
        let temp = tempdir().expect("tempdir");
        let storage = Storage::new_at(temp.path().join("workspace.db")).expect("storage");

        let mut preview_root =
            FileTreeNode::folder("root", "项目库", "项目库", NodeSourceKind::Sample);
        preview_root.children.push(FileTreeNode::file(
            "file-1",
            "说明.pdf",
            "项目库/说明.pdf",
            None,
            NodeSourceKind::LocalFs,
        ));

        let mut favorite = FileTreeNode::folder(
            "favorite-1",
            "收藏节点",
            "收藏节点",
            NodeSourceKind::Favorite,
        );
        favorite.is_favorite = true;

        storage
            .save_state(
                &[favorite.clone()],
                &[],
                &[preview_root.clone()],
                ActiveTab::Workspace,
                Some("demo.xmind"),
            )
            .expect("save");

        let restored = storage
            .load_state()
            .expect("load")
            .expect("state should exist");

        assert_eq!(restored.favorites.len(), 1);
        assert_eq!(restored.preview.len(), 1);
        assert_eq!(restored.preview[0].children[0].name, "说明.pdf");
        assert_eq!(
            restored.last_imported_xmind_name.as_deref(),
            Some("demo.xmind")
        );
    }
}
