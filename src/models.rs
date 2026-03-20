use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum NodeType {
    Folder,
    File,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum NodeSourceKind {
    LocalFs,
    XMind,
    Markdown,
    Template,
    Favorite,
    Virtual,
    Sample,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PersistedTreeKind {
    Favorites,
    Templates,
    Preview,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActiveTab {
    Workspace,
    Dashboard,
    Todo,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TreeScope {
    Favorites,
    Templates,
    Preview,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContextAction {
    Favorite,
    CopyPath,
    OpenLocation,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FileTreeNode {
    pub id: String,
    pub persisted_id: Option<i64>,
    pub parent_persisted_id: Option<i64>,
    pub name: String,
    pub node_type: NodeType,
    pub path: String,
    pub file_path: Option<PathBuf>,
    pub is_open: bool,
    pub is_favorite: bool,
    pub is_virtual: bool,
    pub is_template: bool,
    pub source_kind: NodeSourceKind,
    pub sort_order: i32,
    pub source_ids: Vec<String>,
    pub children: Vec<FileTreeNode>,
}

impl FileTreeNode {
    pub fn folder(
        id: impl Into<String>,
        name: impl Into<String>,
        path: impl Into<String>,
        source_kind: NodeSourceKind,
    ) -> Self {
        let id = id.into();
        Self {
            persisted_id: None,
            parent_persisted_id: None,
            name: name.into(),
            node_type: NodeType::Folder,
            path: path.into(),
            file_path: None,
            is_open: true,
            is_favorite: false,
            is_virtual: false,
            is_template: false,
            source_kind,
            sort_order: 0,
            source_ids: vec![id.clone()],
            id,
            children: Vec::new(),
        }
    }

    pub fn file(
        id: impl Into<String>,
        name: impl Into<String>,
        path: impl Into<String>,
        file_path: Option<PathBuf>,
        source_kind: NodeSourceKind,
    ) -> Self {
        let id = id.into();
        Self {
            persisted_id: None,
            parent_persisted_id: None,
            name: name.into(),
            node_type: NodeType::File,
            path: path.into(),
            file_path,
            is_open: false,
            is_favorite: false,
            is_virtual: false,
            is_template: false,
            source_kind,
            sort_order: 0,
            source_ids: vec![id.clone()],
            id,
            children: Vec::new(),
        }
    }

    pub fn is_folder(&self) -> bool {
        self.node_type == NodeType::Folder
    }

    pub fn is_file(&self) -> bool {
        self.node_type == NodeType::File
    }
}

#[derive(Clone, Debug, Default)]
pub struct DashboardFilters {
    pub keyword: String,
    pub years: Vec<String>,
    pub categories: Vec<String>,
    pub project_name: String,
    pub progresses: Vec<String>,
    pub enterprise: String,
    pub districts: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct DashboardRow {
    pub id: u64,
    pub year: String,
    pub district: String,
    pub category: String,
    pub name: String,
    pub enterprise: String,
    pub progress: String,
}

#[derive(Clone, Debug)]
pub struct FilterOptions {
    pub years: Vec<String>,
    pub categories: Vec<String>,
    pub progresses: Vec<String>,
    pub districts: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct ContextMenuState {
    pub node_id: String,
    pub scope: TreeScope,
}

#[derive(Clone, Debug)]
pub struct DragPayload {
    pub node_id: String,
    pub scope: TreeScope,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropIntent {
    AppendToRoot,
    MountIntoFolder,
    Combine,
}

#[derive(Clone, Debug)]
pub struct DragState {
    pub payload: DragPayload,
}

#[derive(Clone, Debug)]
pub struct PendingDrop {
    pub target_scope: TreeScope,
    pub target_node_id: Option<String>,
    pub intent: DropIntent,
}

#[derive(Clone, Debug)]
pub struct ToastMessage {
    pub text: String,
    pub level: ToastLevel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastLevel {
    Info,
    Success,
    Warning,
    Error,
}
