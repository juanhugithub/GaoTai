use crate::models::{
    ActiveTab, ContextAction, ContextMenuState, DashboardFilters, DashboardRow, DragPayload,
    DragState, DropIntent, FileTreeNode, FilterOptions, NodeSourceKind, PendingDrop, ToastLevel,
    ToastMessage, TreeScope,
};
use crate::storage::{PersistedState, Storage};
use crate::ui;
use crate::xmind::{export_tree_to_markdown, import_markdown, parse_xmind_file};
use arboard::Clipboard;
use eframe::egui;
use rfd::FileDialog;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub struct GaoTaiApp {
    pub active_tab: ActiveTab,
    pub is_busy: bool,
    pub favorite_search: String,
    pub selected_node_id: Option<String>,
    pub last_imported_xmind_name: Option<String>,
    pub favorite_nodes: Vec<FileTreeNode>,
    pub template_nodes: Vec<FileTreeNode>,
    pub preview_nodes: Vec<FileTreeNode>,
    pub context_menu: Option<ContextMenuState>,
    pub drag_state: Option<DragState>,
    pub pending_drop: Option<PendingDrop>,
    pub dashboard_filters: DashboardFilters,
    pub filter_options: FilterOptions,
    pub dashboard_source_rows: Vec<DashboardRow>,
    pub dashboard_result_rows: Vec<DashboardRow>,
    pub total_record_count: usize,
    pub page_number: usize,
    pub page_size: usize,
    pub toast: ToastMessage,
    pub storage_path_label: String,
    storage: Option<Storage>,
    next_id: usize,
}

impl GaoTaiApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        cc.egui_ctx.set_visuals(egui::Visuals::light());

        let storage = Storage::new().ok();
        let storage_path_label = storage
            .as_ref()
            .map(|value| value.db_path().display().to_string())
            .unwrap_or_else(|| "未初始化本地存储".to_owned());

        let mut app = Self {
            active_tab: ActiveTab::Workspace,
            is_busy: false,
            favorite_search: String::new(),
            selected_node_id: None,
            last_imported_xmind_name: None,
            favorite_nodes: Vec::new(),
            template_nodes: Vec::new(),
            preview_nodes: Vec::new(),
            context_menu: None,
            drag_state: None,
            pending_drop: None,
            dashboard_filters: DashboardFilters::default(),
            filter_options: FilterOptions {
                years: vec!["2026", "2025", "2024", "2023"]
                    .into_iter()
                    .map(String::from)
                    .collect(),
                categories: vec![
                    "祖冲之攻关计划",
                    "重点研发计划",
                    "科技合作项目",
                    "企业技术中心项目",
                ]
                .into_iter()
                .map(String::from)
                .collect(),
                progresses: vec!["进行中", "已验收", "未开始"]
                    .into_iter()
                    .map(String::from)
                    .collect(),
                districts: vec!["高新区", "经开区", "主城区", "周市镇"]
                    .into_iter()
                    .map(String::from)
                    .collect(),
            },
            dashboard_source_rows: mock_dashboard_rows(),
            dashboard_result_rows: Vec::new(),
            total_record_count: 0,
            page_number: 1,
            page_size: 8,
            toast: ToastMessage {
                text: "已加载示例数据".to_owned(),
                level: ToastLevel::Info,
            },
            storage_path_label,
            storage,
            next_id: 1,
        };

        app.bootstrap();
        app
    }

    fn bootstrap(&mut self) {
        if let Some(storage) = &self.storage {
            match storage.load_state() {
                Ok(Some(PersistedState {
                    favorites,
                    templates,
                    preview,
                    last_imported_xmind_name,
                    active_tab,
                })) => {
                    self.favorite_nodes = favorites;
                    self.template_nodes = templates;
                    self.preview_nodes = preview;
                    self.last_imported_xmind_name =
                        last_imported_xmind_name.filter(|value| !value.is_empty());
                    self.active_tab = active_tab;
                    self.toast = ToastMessage {
                        text: "已从 SQLite 恢复本地数据".to_owned(),
                        level: ToastLevel::Success,
                    };
                }
                Ok(None) => {
                    self.load_sample_state();
                    let _ = self.persist_state();
                }
                Err(error) => {
                    self.load_sample_state();
                    self.toast = ToastMessage {
                        text: format!("读取本地数据失败，已回退到示例数据：{}", error),
                        level: ToastLevel::Warning,
                    };
                }
            }
        } else {
            self.load_sample_state();
            self.toast = ToastMessage {
                text: "SQLite 初始化失败，当前使用内存态数据".to_owned(),
                level: ToastLevel::Warning,
            };
        }

        self.dashboard_result_rows = self.dashboard_source_rows.clone();
        self.total_record_count = self.dashboard_result_rows.len();
        self.selected_node_id = self.preview_nodes.first().map(|value| value.id.clone());
    }

    fn load_sample_state(&mut self) {
        self.preview_nodes = self.seed_workspace_tree();
        self.favorite_nodes = self.seed_favorites_from_preview();
        self.template_nodes = self.seed_template_tree();
        self.last_imported_xmind_name = None;
        self.active_tab = ActiveTab::Workspace;
    }

    fn seed_favorites_from_preview(&mut self) -> Vec<FileTreeNode> {
        let mut favorites = Vec::new();
        let first_child = self
            .preview_nodes
            .first()
            .and_then(|root| root.children.first().cloned());
        let third_child = self
            .preview_nodes
            .first()
            .and_then(|root| root.children.get(2).cloned());

        if let Some(first) = first_child.as_ref() {
            let mut node = self.clone_for_scope(first, TreeScope::Favorites);
            node.is_favorite = true;
            favorites.push(node);
        }
        if let Some(third) = third_child.as_ref() {
            let mut node = self.clone_for_scope(third, TreeScope::Favorites);
            node.is_favorite = true;
            node.is_open = true;
            favorites.push(node);
        }
        favorites
    }

    pub fn preview_root_path(&self) -> String {
        self.preview_nodes
            .first()
            .map(|node| node.path.clone())
            .unwrap_or_default()
    }

    pub fn filtered_favorite_nodes(&self) -> Vec<FileTreeNode> {
        filter_tree(&self.favorite_nodes, &self.favorite_search)
    }

    pub fn filtered_template_nodes(&self) -> Vec<FileTreeNode> {
        filter_tree(&self.template_nodes, &self.favorite_search)
    }

    pub fn can_generate_folder(&self) -> bool {
        !sanitize_folder_tree(&self.preview_nodes).is_empty()
    }

    pub fn can_save_template(&self) -> bool {
        !self.preview_nodes.is_empty()
    }

    pub fn current_page_rows(&self) -> Vec<DashboardRow> {
        let start = self.page_number.saturating_sub(1) * self.page_size;
        self.dashboard_result_rows
            .iter()
            .skip(start)
            .take(self.page_size)
            .cloned()
            .collect()
    }

    pub fn toast_text(&self) -> &str {
        &self.toast.text
    }

    pub fn total_pages(&self) -> usize {
        ((self.total_record_count + self.page_size.saturating_sub(1)) / self.page_size.max(1))
            .max(1)
    }

    pub fn node_is_favorited(&self, node: &FileTreeNode) -> bool {
        let source_ids = if node.source_ids.is_empty() {
            vec![node.id.clone()]
        } else {
            node.source_ids.clone()
        };

        flatten_nodes(&self.favorite_nodes).iter().any(|favorite| {
            favorite
                .source_ids
                .iter()
                .any(|favorite_id| source_ids.contains(favorite_id))
        })
    }

    pub fn begin_drag(&mut self, node_id: String, scope: TreeScope) {
        self.drag_state = Some(DragState {
            payload: DragPayload { node_id, scope },
        });
    }

    pub fn clear_drag(&mut self) {
        self.drag_state = None;
        self.pending_drop = None;
    }

    pub fn set_drop_target(
        &mut self,
        target_scope: TreeScope,
        target_node_id: Option<String>,
        intent: DropIntent,
    ) {
        self.pending_drop = Some(PendingDrop {
            target_scope,
            target_node_id,
            intent,
        });
    }

    pub fn commit_pending_drop(&mut self) {
        let Some(drag_state) = self.drag_state.clone() else {
            return;
        };
        let Some(pending) = self.pending_drop.clone() else {
            self.clear_drag();
            return;
        };

        let result = self.perform_drop(
            drag_state.payload.scope,
            &drag_state.payload.node_id,
            pending.target_scope,
            pending.target_node_id.as_deref(),
            pending.intent,
        );

        match result {
            Ok(message) => {
                self.toast = ToastMessage {
                    text: message,
                    level: ToastLevel::Success,
                };
                let _ = self.persist_state();
            }
            Err(message) => {
                self.toast = ToastMessage {
                    text: message,
                    level: ToastLevel::Warning,
                };
            }
        }

        self.clear_drag();
    }

    fn perform_drop(
        &mut self,
        source_scope: TreeScope,
        source_node_id: &str,
        target_scope: TreeScope,
        target_node_id: Option<&str>,
        intent: DropIntent,
    ) -> Result<String, String> {
        if target_scope == TreeScope::Templates {
            return Err("模板栏为只读资源库，不能作为拖拽落点".to_owned());
        }

        let source_node = self
            .find_node(source_scope, source_node_id)
            .cloned()
            .ok_or_else(|| "拖拽源节点不存在".to_owned())?;

        match intent {
            DropIntent::AppendToRoot => {
                let mut cloned = self.clone_for_scope(&source_node, target_scope);
                if target_scope == TreeScope::Favorites {
                    cloned.is_favorite = true;
                }
                self.with_scope_nodes_mut(target_scope, |nodes| nodes.push(cloned));
                Ok(format!("已将“{}”添加到目标区域", source_node.name))
            }
            DropIntent::MountIntoFolder => {
                let target_id = target_node_id.ok_or_else(|| "缺少挂载目标".to_owned())?;
                let target_node = self
                    .find_node(target_scope, target_id)
                    .cloned()
                    .ok_or_else(|| "挂载目标不存在".to_owned())?;

                if !target_node.is_folder() {
                    return Err("只有文件夹节点支持挂载，请拖到文件夹上".to_owned());
                }

                if shares_source_identity(&source_node, &target_node) {
                    return Err("不能把节点挂载到自己或同源节点下".to_owned());
                }

                if has_duplicate_child_source(&target_node, &source_node) {
                    return Err("目标文件夹下已存在相同来源的虚拟节点".to_owned());
                }

                let mut cloned = self.clone_for_scope(&source_node, target_scope);
                cloned.is_virtual = true;
                if target_scope == TreeScope::Favorites {
                    cloned.is_favorite = true;
                }

                let child_name = cloned.name.clone();
                let updated =
                    append_child_to_folder(self.scope_nodes_mut(target_scope), target_id, cloned);

                if updated {
                    Ok(format!(
                        "已将“{}”挂载到文件夹“{}”",
                        child_name, target_node.name
                    ))
                } else {
                    Err("挂载失败，未找到目标文件夹".to_owned())
                }
            }
            DropIntent::Combine => {
                let target_id = target_node_id.ok_or_else(|| "缺少组合目标".to_owned())?;
                let target_node = self
                    .find_node(target_scope, target_id)
                    .cloned()
                    .ok_or_else(|| "组合目标不存在".to_owned())?;

                if shares_source_identity(&source_node, &target_node) {
                    return Err("不能与自己或同源节点组合".to_owned());
                }

                let group_prefix = match target_scope {
                    TreeScope::Preview => "画布组合",
                    TreeScope::Favorites => "收藏组合",
                    TreeScope::Templates => "模板组合",
                };

                let mut group = FileTreeNode::folder(
                    self.make_id("virtual-group"),
                    format!(
                        "{}：{} + {}",
                        group_prefix, target_node.name, source_node.name
                    ),
                    format!("{}/{}+{}", group_prefix, target_node.name, source_node.name),
                    NodeSourceKind::Virtual,
                );
                group.is_virtual = true;
                group.source_ids =
                    merge_source_ids(&target_node.source_ids, &source_node.source_ids);
                group.children = vec![
                    self.clone_virtual_child(&target_node, target_scope),
                    self.clone_virtual_child(&source_node, target_scope),
                ];
                if target_scope == TreeScope::Favorites {
                    group.is_favorite = true;
                }

                self.with_scope_nodes_mut(target_scope, |nodes| nodes.push(group));
                Ok(format!(
                    "已组合节点：{} + {}",
                    target_node.name, source_node.name
                ))
            }
        }
    }

    pub fn open_context_menu(&mut self, node_id: String, scope: TreeScope) {
        self.context_menu = Some(ContextMenuState { node_id, scope });
    }

    pub fn close_context_menu(&mut self) {
        self.context_menu = None;
    }

    pub fn on_tree_node_click(&mut self, node_id: String, scope: TreeScope) {
        self.selected_node_id = Some(node_id.clone());
        self.close_context_menu();

        if let Some(node) = self.find_node(scope, &node_id) {
            if node.is_folder() {
                self.with_scope_nodes_mut(scope, |nodes| {
                    toggle_open(nodes, &node_id);
                });
                let _ = self.persist_state();
            }
        }
    }

    pub fn on_tree_node_double_click(&mut self, node_id: String, scope: TreeScope) {
        if let Some(node) = self.find_node(scope, &node_id) {
            if node.is_file() {
                if let Some(path) = &node.file_path {
                    match open_path(path) {
                        Ok(_) => {
                            self.toast = success_toast(format!("已打开文件：{}", path.display()))
                        }
                        Err(error) => self.toast = error_toast(format!("打开文件失败：{}", error)),
                    }
                }
            }
        }
    }

    pub fn on_toggle_favorite(&mut self, node_id: String, scope: TreeScope) {
        let Some(node) = self.find_node(scope, &node_id).cloned() else {
            return;
        };

        if self.node_is_favorited(&node) {
            let source_ids = if node.source_ids.is_empty() {
                vec![node.id.clone()]
            } else {
                node.source_ids.clone()
            };
            self.favorite_nodes
                .retain(|favorite| !shares_any_id(&favorite.source_ids, &source_ids));
            self.toast = success_toast(format!("已取消收藏：{}", node.name));
        } else {
            let mut favorite = self.clone_for_scope(&node, TreeScope::Favorites);
            favorite.is_favorite = true;
            self.favorite_nodes.push(favorite);
            self.toast = success_toast(format!("已收藏节点：{}", node.name));
        }

        let _ = self.persist_state();
    }

    pub fn on_context_action(&mut self, action: ContextAction) {
        let Some(menu) = self.context_menu.clone() else {
            return;
        };
        let Some(node) = self.find_node(menu.scope, &menu.node_id).cloned() else {
            return;
        };

        match action {
            ContextAction::Favorite => self.on_toggle_favorite(node.id.clone(), menu.scope),
            ContextAction::CopyPath => {
                match Clipboard::new()
                    .and_then(|mut clipboard| clipboard.set_text(node.path.clone()))
                {
                    Ok(_) => self.toast = success_toast(format!("已复制路径：{}", node.path)),
                    Err(error) => self.toast = error_toast(format!("复制路径失败：{}", error)),
                }
            }
            ContextAction::OpenLocation => {
                let open_target = node
                    .file_path
                    .clone()
                    .map(|path| {
                        if path.is_file() {
                            path.parent().map(Path::to_path_buf).unwrap_or(path)
                        } else {
                            path
                        }
                    })
                    .unwrap_or_else(|| PathBuf::from(&node.path));

                match open_path(&open_target) {
                    Ok(_) => {
                        self.toast =
                            success_toast(format!("已打开文件所在位置：{}", open_target.display()))
                    }
                    Err(error) => self.toast = error_toast(format!("打开位置失败：{}", error)),
                }
            }
        }

        self.close_context_menu();
    }

    pub fn on_pick_local_folder(&mut self) {
        if let Some(folder_path) = FileDialog::new().pick_folder() {
            self.is_busy = true;
            match build_tree_from_fs(self, &folder_path) {
                Ok(tree) => {
                    self.preview_nodes = tree;
                    self.selected_node_id = self.preview_nodes.first().map(|node| node.id.clone());
                    self.last_imported_xmind_name = None;
                    self.toast =
                        success_toast(format!("已载入本地目录：{}", folder_path.display()));
                    let _ = self.persist_state();
                }
                Err(error) => self.toast = error_toast(format!("载入目录失败：{}", error)),
            }
            self.is_busy = false;
        }
    }

    pub fn on_import_xmind(&mut self) {
        if let Some(file_path) = FileDialog::new()
            .add_filter("XMind", &["xmind"])
            .pick_file()
        {
            self.is_busy = true;
            let mut seed = self.next_id;
            let mut id_factory = |prefix: &str| {
                seed += 1;
                format!("{}-{}", prefix, seed)
            };
            match parse_xmind_file(&mut id_factory, &file_path) {
                Ok(mut nodes) => {
                    self.next_id = seed;
                    normalize_tree(&mut nodes, NodeSourceKind::XMind, false);
                    self.preview_nodes = nodes;
                    self.last_imported_xmind_name = file_path
                        .file_name()
                        .map(|value| value.to_string_lossy().to_string());
                    self.selected_node_id = self.preview_nodes.first().map(|node| node.id.clone());
                    self.toast = success_toast(format!(
                        "已解析 XMind：{}",
                        self.last_imported_xmind_name
                            .clone()
                            .unwrap_or_else(|| "未命名脑图".to_owned())
                    ));
                    let _ = self.persist_state();
                }
                Err(error) => self.toast = error_toast(format!("解析 XMind 失败：{}", error)),
            }
            self.is_busy = false;
        }
    }

    pub fn on_import_markdown(&mut self) {
        if let Some(file_path) = FileDialog::new()
            .add_filter("Markdown", &["md", "markdown"])
            .pick_file()
        {
            match fs::read_to_string(&file_path) {
                Ok(content) => {
                    let mut seed = self.next_id;
                    let mut id_factory = |prefix: &str| {
                        seed += 1;
                        format!("{}-{}", prefix, seed)
                    };
                    match import_markdown(&mut id_factory, &content) {
                        Ok(mut nodes) => {
                            self.next_id = seed;
                            normalize_tree(&mut nodes, NodeSourceKind::Markdown, false);
                            self.preview_nodes = nodes;
                            self.last_imported_xmind_name = None;
                            self.selected_node_id =
                                self.preview_nodes.first().map(|node| node.id.clone());
                            self.toast =
                                success_toast(format!("已导入 Markdown：{}", file_path.display()));
                            let _ = self.persist_state();
                        }
                        Err(error) => {
                            self.toast = error_toast(format!("导入 Markdown 失败：{}", error))
                        }
                    }
                }
                Err(error) => self.toast = error_toast(format!("读取 Markdown 失败：{}", error)),
            }
        }
    }

    pub fn on_export_markdown(&mut self) {
        if self.preview_nodes.is_empty() {
            self.toast = warning_toast("当前画布为空，无法导出 Markdown");
            return;
        }

        if let Some(path) = FileDialog::new()
            .add_filter("Markdown", &["md"])
            .set_file_name("workspace-export.md")
            .save_file()
        {
            let content = export_tree_to_markdown(&self.preview_nodes);
            match fs::write(&path, content) {
                Ok(_) => self.toast = success_toast(format!("已导出 Markdown：{}", path.display())),
                Err(error) => self.toast = error_toast(format!("导出 Markdown 失败：{}", error)),
            }
        }
    }

    pub fn on_generate_folder(&mut self) {
        let folder_nodes = sanitize_folder_tree(&self.preview_nodes);
        if folder_nodes.is_empty() {
            self.toast = warning_toast("当前没有可生成的目录结构");
            return;
        }

        if let Some(target_root) = FileDialog::new().pick_folder() {
            for node in &folder_nodes {
                if let Err(error) = write_folder_tree(&target_root, node) {
                    self.toast = error_toast(format!("生成目录失败：{}", error));
                    return;
                }
            }
            self.toast = success_toast(format!("目录结构已生成到：{}", target_root.display()));
        }
    }

    pub fn on_save_template(&mut self) {
        let folder_nodes = sanitize_folder_tree(&self.preview_nodes);
        if folder_nodes.is_empty() {
            self.toast = warning_toast("当前画布没有可保存的文件夹结构");
            return;
        }

        let template_name = format!("模板-{}", chrono::Local::now().format("%H%M%S"));
        let mut root = FileTreeNode::folder(
            self.make_id("template-root"),
            template_name.clone(),
            template_name.clone(),
            NodeSourceKind::Template,
        );
        root.is_template = true;
        root.children = folder_nodes
            .iter()
            .map(|node| {
                let mut cloned = self.clone_for_scope(node, TreeScope::Templates);
                cloned.is_template = true;
                cloned
            })
            .collect();
        self.template_nodes.insert(0, root);
        self.toast = success_toast(format!("已保存模板：{}", template_name));
        let _ = self.persist_state();
    }

    pub fn on_search(&mut self) {
        let filters = self.collect_filter_params();
        self.dashboard_result_rows = self
            .dashboard_source_rows
            .iter()
            .filter(|row| dashboard_row_matches(row, &filters))
            .cloned()
            .collect();
        self.total_record_count = self.dashboard_result_rows.len();
        self.page_number = 1;
        self.toast = success_toast(format!("搜索完成，共 {} 条记录", self.total_record_count));
    }

    pub fn on_reset(&mut self) {
        self.dashboard_filters = DashboardFilters::default();
        self.dashboard_result_rows = self.dashboard_source_rows.clone();
        self.total_record_count = self.dashboard_result_rows.len();
        self.page_number = 1;
        self.toast = success_toast("已重置所有筛选条件");
    }

    pub fn on_export(&mut self) {
        let filters = self.collect_filter_params();
        let rows: Vec<DashboardRow> = self
            .dashboard_source_rows
            .iter()
            .filter(|row| dashboard_row_matches(row, &filters))
            .cloned()
            .collect();

        if let Some(path) = FileDialog::new()
            .add_filter("CSV", &["csv"])
            .set_file_name("dashboard-export.csv")
            .save_file()
        {
            let mut csv = String::from("ID,年度,区镇,项目类别,项目名称,企业名称,项目进度\n");
            for row in rows {
                csv.push_str(&format!(
                    "\"{}\",\"{}\",\"{}\",\"{}\",\"{}\",\"{}\",\"{}\"\n",
                    row.id,
                    row.year,
                    row.district,
                    row.category,
                    row.name,
                    row.enterprise,
                    row.progress
                ));
            }
            match fs::write(&path, csv) {
                Ok(_) => self.toast = success_toast(format!("已导出数据：{}", path.display())),
                Err(error) => self.toast = error_toast(format!("导出失败：{}", error)),
            }
        }
    }

    pub fn on_page_change(&mut self, page_number: usize, page_size: usize) {
        self.page_size = page_size.max(1);
        self.page_number = page_number.clamp(1, self.total_pages());
    }

    pub fn on_view_item(&mut self, id: u64) {
        self.toast = info_toast(format!("查看项目详情：{}", id));
    }

    pub fn on_edit_item(&mut self, id: u64) {
        self.toast = info_toast(format!("编辑项目：{}", id));
    }

    pub fn update_active_tab(&mut self, tab: ActiveTab) {
        self.active_tab = tab;
        let _ = self.persist_state();
    }

    fn collect_filter_params(&self) -> DashboardFilters {
        DashboardFilters {
            keyword: self.dashboard_filters.keyword.trim().to_owned(),
            years: self.dashboard_filters.years.clone(),
            categories: self.dashboard_filters.categories.clone(),
            project_name: self.dashboard_filters.project_name.trim().to_owned(),
            progresses: self.dashboard_filters.progresses.clone(),
            enterprise: self.dashboard_filters.enterprise.trim().to_owned(),
            districts: self.dashboard_filters.districts.clone(),
        }
    }

    fn persist_state(&self) -> Result<(), String> {
        let Some(storage) = &self.storage else {
            return Ok(());
        };

        storage
            .save_state(
                &self.favorite_nodes,
                &self.template_nodes,
                &self.preview_nodes,
                self.active_tab,
                self.last_imported_xmind_name.as_deref(),
            )
            .map_err(|error| error.to_string())
    }

    fn scope_nodes_mut(&mut self, scope: TreeScope) -> &mut Vec<FileTreeNode> {
        match scope {
            TreeScope::Favorites => &mut self.favorite_nodes,
            TreeScope::Templates => &mut self.template_nodes,
            TreeScope::Preview => &mut self.preview_nodes,
        }
    }

    fn with_scope_nodes_mut<F>(&mut self, scope: TreeScope, f: F)
    where
        F: FnOnce(&mut Vec<FileTreeNode>),
    {
        f(self.scope_nodes_mut(scope));
    }

    fn find_node(&self, scope: TreeScope, node_id: &str) -> Option<&FileTreeNode> {
        let nodes = match scope {
            TreeScope::Favorites => &self.favorite_nodes,
            TreeScope::Templates => &self.template_nodes,
            TreeScope::Preview => &self.preview_nodes,
        };
        find_node(nodes, node_id)
    }

    fn make_id(&mut self, prefix: &str) -> String {
        self.next_id += 1;
        format!("{}-{}", prefix, self.next_id)
    }

    fn clone_for_scope(&mut self, node: &FileTreeNode, target_scope: TreeScope) -> FileTreeNode {
        let mut cloned = node.clone();
        cloned.id = self.make_id("node");
        cloned.persisted_id = None;
        cloned.parent_persisted_id = None;
        cloned.sort_order = 0;
        cloned.source_kind = match target_scope {
            TreeScope::Favorites => NodeSourceKind::Favorite,
            TreeScope::Templates => NodeSourceKind::Template,
            TreeScope::Preview => {
                if node.is_virtual {
                    NodeSourceKind::Virtual
                } else {
                    node.source_kind
                }
            }
        };
        cloned.is_virtual = target_scope != TreeScope::Templates && node.is_virtual;
        cloned.children = node
            .children
            .iter()
            .map(|child| self.clone_for_scope(child, target_scope))
            .collect();
        cloned
    }

    fn clone_virtual_child(
        &mut self,
        node: &FileTreeNode,
        target_scope: TreeScope,
    ) -> FileTreeNode {
        let mut cloned = self.clone_for_scope(node, target_scope);
        cloned.is_virtual = true;
        cloned.is_open = true;
        cloned.source_kind = NodeSourceKind::Virtual;
        cloned
    }

    fn seed_workspace_tree(&mut self) -> Vec<FileTreeNode> {
        let mut root = FileTreeNode::folder(
            self.make_id("sample-folder"),
            "我的项目库",
            "我的项目库",
            NodeSourceKind::Sample,
        );
        root.children = vec![
            FileTreeNode::file(
                self.make_id("sample-file"),
                "2025申报书.pdf",
                "我的项目库/2025申报书.pdf",
                None,
                NodeSourceKind::Sample,
            ),
            FileTreeNode::file(
                self.make_id("sample-file"),
                "技术路线图.xmind",
                "我的项目库/技术路线图.xmind",
                None,
                NodeSourceKind::Sample,
            ),
            {
                let mut support = FileTreeNode::folder(
                    self.make_id("sample-folder"),
                    "支撑材料",
                    "我的项目库/支撑材料",
                    NodeSourceKind::Sample,
                );
                support.children = vec![
                    FileTreeNode::file(
                        self.make_id("sample-file"),
                        "检测报告.docx",
                        "我的项目库/支撑材料/检测报告.docx",
                        None,
                        NodeSourceKind::Sample,
                    ),
                    {
                        let mut archive = FileTreeNode::folder(
                            self.make_id("sample-folder"),
                            "附件归档",
                            "我的项目库/支撑材料/附件归档",
                            NodeSourceKind::Sample,
                        );
                        archive.is_open = false;
                        archive.children = vec![FileTreeNode::file(
                            self.make_id("sample-file"),
                            "预算明细.xlsx",
                            "我的项目库/支撑材料/附件归档/预算明细.xlsx",
                            None,
                            NodeSourceKind::Sample,
                        )];
                        archive
                    },
                ];
                support
            },
        ];
        vec![root]
    }

    fn seed_template_tree(&mut self) -> Vec<FileTreeNode> {
        let mut root = FileTreeNode::folder(
            self.make_id("template-root"),
            "申报模板",
            "申报模板",
            NodeSourceKind::Template,
        );
        root.is_template = true;
        root.children = vec![
            {
                let mut node = FileTreeNode::folder(
                    self.make_id("template-folder"),
                    "基础资料",
                    "申报模板/基础资料",
                    NodeSourceKind::Template,
                );
                node.is_template = true;
                node.children = vec![{
                    let mut child = FileTreeNode::folder(
                        self.make_id("template-folder"),
                        "营业执照",
                        "申报模板/基础资料/营业执照",
                        NodeSourceKind::Template,
                    );
                    child.is_template = true;
                    child.is_open = false;
                    child
                }];
                node
            },
            {
                let mut node = FileTreeNode::folder(
                    self.make_id("template-folder"),
                    "财务资料",
                    "申报模板/财务资料",
                    NodeSourceKind::Template,
                );
                node.is_template = true;
                node.is_open = false;
                node
            },
        ];
        vec![root]
    }
}

impl eframe::App for GaoTaiApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ui::render_app(self, ctx);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        let _ = self.persist_state();
    }
}

fn normalize_tree(nodes: &mut [FileTreeNode], source_kind: NodeSourceKind, is_template: bool) {
    for (index, node) in nodes.iter_mut().enumerate() {
        node.source_kind = source_kind;
        node.is_template = is_template;
        node.sort_order = index as i32;
        normalize_tree(&mut node.children, source_kind, is_template);
    }
}

fn success_toast(text: impl Into<String>) -> ToastMessage {
    ToastMessage {
        text: text.into(),
        level: ToastLevel::Success,
    }
}

fn info_toast(text: impl Into<String>) -> ToastMessage {
    ToastMessage {
        text: text.into(),
        level: ToastLevel::Info,
    }
}

fn warning_toast(text: impl Into<String>) -> ToastMessage {
    ToastMessage {
        text: text.into(),
        level: ToastLevel::Warning,
    }
}

fn error_toast(text: impl Into<String>) -> ToastMessage {
    ToastMessage {
        text: text.into(),
        level: ToastLevel::Error,
    }
}

fn mock_dashboard_rows() -> Vec<DashboardRow> {
    vec![
        DashboardRow {
            id: 1,
            year: "2025".to_owned(),
            district: "高新区".to_owned(),
            category: "祖冲之攻关计划".to_owned(),
            name: "面向高端科学仪器的高性能气相色谱系统".to_owned(),
            enterprise: "苏州清碳科技有限公司".to_owned(),
            progress: "进行中".to_owned(),
        },
        DashboardRow {
            id: 2,
            year: "2025".to_owned(),
            district: "经开区".to_owned(),
            category: "祖冲之攻关计划".to_owned(),
            name: "6400MT/s 速率 DDR5 内存接口芯片研发".to_owned(),
            enterprise: "瀚起电子科技(昆山)有限公司".to_owned(),
            progress: "已验收".to_owned(),
        },
        DashboardRow {
            id: 3,
            year: "2025".to_owned(),
            district: "主城区".to_owned(),
            category: "科技合作项目".to_owned(),
            name: "无人机集群智能协同技术研究".to_owned(),
            enterprise: "江苏智云天工科技有限公司".to_owned(),
            progress: "进行中".to_owned(),
        },
        DashboardRow {
            id: 4,
            year: "2024".to_owned(),
            district: "高新区".to_owned(),
            category: "重点研发计划".to_owned(),
            name: "新能源汽车核心部件轻量化技术开发".to_owned(),
            enterprise: "昆山长鹰新材料科技股份有限公司".to_owned(),
            progress: "已验收".to_owned(),
        },
        DashboardRow {
            id: 5,
            year: "2024".to_owned(),
            district: "周市镇".to_owned(),
            category: "企业技术中心项目".to_owned(),
            name: "5G 通信基站用高频高速覆铜板研发".to_owned(),
            enterprise: "苏州生益科技有限公司".to_owned(),
            progress: "未开始".to_owned(),
        },
        DashboardRow {
            id: 6,
            year: "2026".to_owned(),
            district: "经开区".to_owned(),
            category: "重点研发计划".to_owned(),
            name: "智能制造工艺数字孪生平台建设".to_owned(),
            enterprise: "昆山智造研究院".to_owned(),
            progress: "进行中".to_owned(),
        },
    ]
}

fn filter_tree(nodes: &[FileTreeNode], keyword: &str) -> Vec<FileTreeNode> {
    let keyword = keyword.trim().to_lowercase();
    if keyword.is_empty() {
        return nodes.to_vec();
    }

    nodes
        .iter()
        .filter_map(|node| {
            let filtered_children = filter_tree(&node.children, &keyword);
            let current_match = node.name.to_lowercase().contains(&keyword)
                || node.path.to_lowercase().contains(&keyword);

            if current_match || !filtered_children.is_empty() {
                let mut cloned = node.clone();
                cloned.is_open = true;
                cloned.children = filtered_children;
                Some(cloned)
            } else {
                None
            }
        })
        .collect()
}

fn sanitize_folder_tree(nodes: &[FileTreeNode]) -> Vec<FileTreeNode> {
    nodes
        .iter()
        .filter(|node| node.is_folder())
        .map(|node| {
            let mut cloned = node.clone();
            cloned.children = sanitize_folder_tree(&node.children);
            cloned
        })
        .collect()
}

fn flatten_nodes(nodes: &[FileTreeNode]) -> Vec<FileTreeNode> {
    let mut result = Vec::new();
    for node in nodes {
        result.push(node.clone());
        result.extend(flatten_nodes(&node.children));
    }
    result
}

fn find_node<'a>(nodes: &'a [FileTreeNode], node_id: &str) -> Option<&'a FileTreeNode> {
    for node in nodes {
        if node.id == node_id {
            return Some(node);
        }
        if let Some(found) = find_node(&node.children, node_id) {
            return Some(found);
        }
    }
    None
}

fn toggle_open(nodes: &mut [FileTreeNode], node_id: &str) -> bool {
    for node in nodes {
        if node.id == node_id {
            node.is_open = !node.is_open;
            return true;
        }
        if toggle_open(&mut node.children, node_id) {
            return true;
        }
    }
    false
}

fn append_child_to_folder(nodes: &mut [FileTreeNode], node_id: &str, child: FileTreeNode) -> bool {
    for node in nodes {
        if node.id == node_id && node.is_folder() {
            let mut child = child;
            child.sort_order = node.children.len() as i32;
            node.children.push(child);
            return true;
        }
        if append_child_to_folder(&mut node.children, node_id, child.clone()) {
            return true;
        }
    }
    false
}

fn shares_any_id(left: &[String], right: &[String]) -> bool {
    left.iter().any(|id| right.contains(id))
}

fn shares_source_identity(left: &FileTreeNode, right: &FileTreeNode) -> bool {
    shares_any_id(&left.source_ids, &right.source_ids)
}

fn merge_source_ids(left: &[String], right: &[String]) -> Vec<String> {
    let mut merged = left.to_vec();
    for id in right {
        if !merged.contains(id) {
            merged.push(id.clone());
        }
    }
    merged
}

fn has_duplicate_child_source(folder: &FileTreeNode, incoming: &FileTreeNode) -> bool {
    folder
        .children
        .iter()
        .any(|child| shares_any_id(&child.source_ids, &incoming.source_ids))
}

fn dashboard_row_matches(row: &DashboardRow, filters: &DashboardFilters) -> bool {
    let keyword = filters.keyword.to_lowercase();
    let project_name = filters.project_name.to_lowercase();
    let enterprise = filters.enterprise.to_lowercase();

    let keyword_match = keyword.is_empty()
        || [
            row.name.to_lowercase(),
            row.enterprise.to_lowercase(),
            row.category.to_lowercase(),
            row.district.to_lowercase(),
        ]
        .iter()
        .any(|value| value.contains(&keyword));
    let year_match = filters.years.is_empty() || filters.years.contains(&row.year);
    let category_match =
        filters.categories.is_empty() || filters.categories.contains(&row.category);
    let project_match = project_name.is_empty() || row.name.to_lowercase().contains(&project_name);
    let progress_match =
        filters.progresses.is_empty() || filters.progresses.contains(&row.progress);
    let enterprise_match =
        enterprise.is_empty() || row.enterprise.to_lowercase().contains(&enterprise);
    let district_match = filters.districts.is_empty() || filters.districts.contains(&row.district);

    keyword_match
        && year_match
        && category_match
        && project_match
        && progress_match
        && enterprise_match
        && district_match
}

fn build_tree_from_fs(app: &mut GaoTaiApp, root_path: &Path) -> Result<Vec<FileTreeNode>, String> {
    let root_name = root_path
        .file_name()
        .map(|value| value.to_string_lossy().to_string())
        .unwrap_or_else(|| root_path.display().to_string());

    let mut root = FileTreeNode::folder(
        app.make_id("folder"),
        root_name,
        root_path.display().to_string(),
        NodeSourceKind::LocalFs,
    );
    root.children = read_dir_nodes(app, root_path)?;
    Ok(vec![root])
}

fn read_dir_nodes(app: &mut GaoTaiApp, dir: &Path) -> Result<Vec<FileTreeNode>, String> {
    let mut directories = Vec::new();
    let mut files = Vec::new();

    let read_dir = fs::read_dir(dir).map_err(|error| error.to_string())?;
    for entry in read_dir {
        let entry = entry.map_err(|error| error.to_string())?;
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if path.is_dir() {
            let mut node = FileTreeNode::folder(
                app.make_id("folder"),
                name,
                path.display().to_string(),
                NodeSourceKind::LocalFs,
            );
            node.is_open = false;
            node.children = read_dir_nodes(app, &path)?;
            directories.push(node);
        } else {
            files.push(FileTreeNode::file(
                app.make_id("file"),
                name,
                path.display().to_string(),
                Some(path),
                NodeSourceKind::LocalFs,
            ));
        }
    }

    directories.sort_by(|left, right| left.name.cmp(&right.name));
    files.sort_by(|left, right| left.name.cmp(&right.name));
    directories.extend(files);
    Ok(directories)
}

fn write_folder_tree(target_root: &Path, node: &FileTreeNode) -> Result<(), String> {
    if !node.is_folder() {
        return Ok(());
    }
    let current = target_root.join(&node.name);
    std::fs::create_dir_all(&current).map_err(|error| error.to_string())?;
    for child in &node.children {
        if child.is_folder() {
            write_folder_tree(&current, child)?;
        }
    }
    Ok(())
}

fn open_path(path: &Path) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        Command::new("explorer")
            .arg(path)
            .spawn()
            .map_err(|error| error.to_string())?;
        return Ok(());
    }

    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg(path)
            .spawn()
            .map_err(|error| error.to_string())?;
        return Ok(());
    }

    #[cfg(target_os = "linux")]
    {
        Command::new("xdg-open")
            .arg(path)
            .spawn()
            .map_err(|error| error.to_string())?;
        return Ok(());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::NodeType;

    #[test]
    fn dashboard_filter_matches_keyword_and_year() {
        let row = DashboardRow {
            id: 1,
            year: "2025".to_owned(),
            district: "高新区".to_owned(),
            category: "祖冲之攻关计划".to_owned(),
            name: "高性能色谱系统".to_owned(),
            enterprise: "苏州清碳科技有限公司".to_owned(),
            progress: "进行中".to_owned(),
        };
        let filters = DashboardFilters {
            keyword: "色谱".to_owned(),
            years: vec!["2025".to_owned()],
            ..DashboardFilters::default()
        };
        assert!(dashboard_row_matches(&row, &filters));
    }

    #[test]
    fn append_child_mounts_to_folder() {
        let mut root = FileTreeNode::folder("1", "root", "root", NodeSourceKind::Sample);
        let child = FileTreeNode::folder("2", "child", "root/child", NodeSourceKind::Virtual);
        let changed = append_child_to_folder(std::slice::from_mut(&mut root), "1", child);
        assert!(changed);
        assert_eq!(root.children.len(), 1);
    }

    #[test]
    fn duplicate_child_detection_works() {
        let mut folder = FileTreeNode::folder("1", "root", "root", NodeSourceKind::Sample);
        folder.children.push(FileTreeNode {
            id: "2".to_owned(),
            persisted_id: None,
            parent_persisted_id: None,
            name: "same".to_owned(),
            node_type: NodeType::Folder,
            path: "root/same".to_owned(),
            file_path: None,
            is_open: true,
            is_favorite: false,
            is_virtual: true,
            is_template: false,
            source_kind: NodeSourceKind::Virtual,
            sort_order: 0,
            source_ids: vec!["src-1".to_owned()],
            children: Vec::new(),
        });
        let incoming = FileTreeNode {
            id: "3".to_owned(),
            persisted_id: None,
            parent_persisted_id: None,
            name: "incoming".to_owned(),
            node_type: NodeType::Folder,
            path: "incoming".to_owned(),
            file_path: None,
            is_open: true,
            is_favorite: false,
            is_virtual: true,
            is_template: false,
            source_kind: NodeSourceKind::Virtual,
            sort_order: 0,
            source_ids: vec!["src-1".to_owned()],
            children: Vec::new(),
        };
        assert!(has_duplicate_child_source(&folder, &incoming));
    }
}
