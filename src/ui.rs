use crate::app::GaoTaiApp;
use crate::models::{
    ActiveTab, ContextAction, DashboardRow, DropIntent, FileTreeNode, ToastLevel, TreeScope,
};
use egui::{
    self, Align, Color32, CornerRadius, Frame, Id, Layout, Margin, RichText, ScrollArea, Sense,
    Stroke, TextEdit, Ui, Vec2,
};

pub fn render_app(app: &mut GaoTaiApp, ctx: &egui::Context) {
    let pointer_released = ctx.input(|input| input.pointer.any_released());

    render_top_bar(app, ctx);
    render_status_bar(app, ctx);

    egui::CentralPanel::default()
        .frame(Frame::default().fill(Color32::from_rgb(245, 247, 250)))
        .show(ctx, |ui| {
            ui.add_space(12.0);
            match app.active_tab {
                ActiveTab::Workspace => render_workspace(ui, app),
                ActiveTab::Dashboard => render_dashboard(ui, app),
                ActiveTab::Todo => render_todo(ui),
            }
        });

    if pointer_released {
        if app.pending_drop.is_some() {
            app.commit_pending_drop();
        } else if app.drag_state.is_some() {
            app.clear_drag();
        }
    }
}

fn render_top_bar(app: &mut GaoTaiApp, ctx: &egui::Context) {
    egui::TopBottomPanel::top("top_bar")
        .frame(Frame::default().fill(Color32::from_rgb(248, 249, 251)))
        .show(ctx, |ui| {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                render_tab_button(ui, app, ActiveTab::Workspace, "文件管理");
                render_tab_button(ui, app, ActiveTab::Dashboard, "数据看台");
                render_tab_button(ui, app, ActiveTab::Todo, "待开发页面");
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new("高台工作台")
                            .size(18.0)
                            .strong()
                            .color(Color32::from_rgb(28, 43, 65)),
                    );
                });
            });
            ui.add_space(6.0);
        });
}

fn render_status_bar(app: &mut GaoTaiApp, ctx: &egui::Context) {
    egui::TopBottomPanel::bottom("status_bar")
        .resizable(false)
        .default_height(30.0)
        .frame(Frame::default().fill(Color32::from_rgb(249, 250, 252)))
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                let color = match app.toast.level {
                    ToastLevel::Info => Color32::from_rgb(59, 130, 246),
                    ToastLevel::Success => Color32::from_rgb(16, 124, 16),
                    ToastLevel::Warning => Color32::from_rgb(194, 96, 0),
                    ToastLevel::Error => Color32::from_rgb(196, 43, 28),
                };
                ui.label(RichText::new(app.toast_text()).color(color));
                ui.separator();
                ui.label(
                    RichText::new(format!("SQLite: {}", app.storage_path_label))
                        .color(Color32::from_gray(110))
                        .size(12.0),
                );
                if let Some(drag_state) = &app.drag_state {
                    ui.separator();
                    ui.label(
                        RichText::new(format!("拖拽中：{}", drag_state.payload.node_id))
                            .color(Color32::from_rgb(37, 99, 235))
                            .size(12.0),
                    );
                }
            });
        });
}

fn render_tab_button(ui: &mut Ui, app: &mut GaoTaiApp, tab: ActiveTab, label: &str) {
    let selected = app.active_tab == tab;
    let fill = if selected {
        Color32::WHITE
    } else {
        Color32::from_rgb(241, 243, 246)
    };
    let stroke = if selected {
        Stroke::new(1.0, Color32::from_rgb(37, 99, 235))
    } else {
        Stroke::new(1.0, Color32::from_rgb(220, 224, 230))
    };

    let button = egui::Button::new(RichText::new(label).strong())
        .min_size(Vec2::new(110.0, 34.0))
        .fill(fill)
        .stroke(stroke)
        .corner_radius(10.0);

    if ui.add(button).clicked() {
        app.update_active_tab(tab);
    }
}

fn render_workspace(ui: &mut Ui, app: &mut GaoTaiApp) {
    ui.horizontal_top(|ui| {
        render_left_panel(ui, app);
        ui.add_space(12.0);
        render_right_panel(ui, app);
    });
}

fn render_left_panel(ui: &mut Ui, app: &mut GaoTaiApp) {
    winui_card().show(ui, |ui| {
        ui.set_width(330.0);
        ui.vertical(|ui| {
            ui.add(
                TextEdit::singleline(&mut app.favorite_search)
                    .hint_text("搜索收藏节点或模板...")
                    .desired_width(f32::INFINITY),
            );
            ui.add_space(8.0);
            section_title(ui, "收藏栏");
            render_tree_section(
                ui,
                app,
                TreeScope::Favorites,
                app.filtered_favorite_nodes(),
                280.0,
            );
            ui.add_space(8.0);
            section_title(ui, "模板栏");
            render_tree_section(
                ui,
                app,
                TreeScope::Templates,
                app.filtered_template_nodes(),
                330.0,
            );
        });
    });
}

fn render_right_panel(ui: &mut Ui, app: &mut GaoTaiApp) {
    ui.vertical(|ui| {
        ui.horizontal(|ui| {
            let mut path = app.preview_root_path();
            ui.add_sized(
                [ui.available_width() - 170.0, 34.0],
                TextEdit::singleline(&mut path).interactive(false),
            );
            if ui
                .add_sized(
                    [160.0, 34.0],
                    egui::Button::new("选取本地目录").corner_radius(10.0),
                )
                .clicked()
            {
                app.on_pick_local_folder();
            }
        });

        ui.add_space(8.0);

        winui_card().show(ui, |ui| {
            ui.set_min_height(560.0);
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new("当前预览").strong().size(16.0));
                    ui.label(
                        RichText::new("支持选中、双击打开、右键菜单、鼠标拖放")
                            .size(12.0)
                            .color(Color32::from_gray(128)),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if app.is_busy {
                        ui.label(
                            RichText::new("处理中...")
                                .color(Color32::from_rgb(37, 99, 235))
                                .strong(),
                        );
                    }
                });
            });
            ui.separator();

            if app.preview_nodes.is_empty() {
                ui.add_space(180.0);
                ui.centered_and_justified(|ui| {
                    ui.vertical_centered(|ui| {
                        ui.label(RichText::new("文件画布预览").heading());
                        ui.label(
                            RichText::new("这里展示本地目录树、XMind、Markdown 和虚拟组合结构")
                                .color(Color32::from_gray(140)),
                        );
                    });
                });
            } else {
                let preview_nodes = app.preview_nodes.clone();
                render_tree_section(ui, app, TreeScope::Preview, preview_nodes, 480.0);
            }
        });

        ui.add_space(8.0);

        winui_card().show(ui, |ui| {
            ui.set_height(104.0);
            ui.horizontal_wrapped(|ui| {
                if render_action_card(
                    ui,
                    "导入 XMind",
                    app.last_imported_xmind_name
                        .as_deref()
                        .unwrap_or("解析脑图生成虚拟目录"),
                    true,
                    false,
                )
                .clicked()
                {
                    app.on_import_xmind();
                }

                if render_action_card(ui, "导入 Markdown", "从 Markdown 树结构导入", true, false)
                    .clicked()
                {
                    app.on_import_markdown();
                }

                if render_action_card(
                    ui,
                    "导出 Markdown",
                    "把当前画布导出为 Markdown",
                    !app.preview_nodes.is_empty(),
                    false,
                )
                .clicked()
                {
                    app.on_export_markdown();
                }

                if render_action_card(
                    ui,
                    "生成目录",
                    "仅按文件夹结构创建目录",
                    app.can_generate_folder(),
                    true,
                )
                .clicked()
                {
                    app.on_generate_folder();
                }

                if render_action_card(
                    ui,
                    "存为模板",
                    "保存当前画布结构供复用",
                    app.can_save_template(),
                    false,
                )
                .clicked()
                {
                    app.on_save_template();
                }
            });
        });
    });
}

fn render_tree_section(
    ui: &mut Ui,
    app: &mut GaoTaiApp,
    scope: TreeScope,
    nodes: Vec<FileTreeNode>,
    max_height: f32,
) {
    let area_id = Id::new(("tree-section", scope as u8, max_height as i32));
    ScrollArea::vertical()
        .id_salt(area_id)
        .max_height(max_height)
        .show(ui, |ui| {
            let is_root_drop_target = app
                .pending_drop
                .as_ref()
                .map(|value| {
                    value.target_scope == scope
                        && value.target_node_id.is_none()
                        && value.intent == DropIntent::AppendToRoot
                })
                .unwrap_or(false);

            let root_frame = Frame::default()
                .inner_margin(Margin::same(6))
                .stroke(Stroke::new(
                    1.0,
                    if is_root_drop_target {
                        Color32::from_rgb(37, 99, 235)
                    } else {
                        Color32::TRANSPARENT
                    },
                ))
                .corner_radius(12.0);

            root_frame.show(ui, |ui| {
                for node in nodes {
                    render_tree_node(ui, app, &node, scope, 0);
                }
            });

            if app.drag_state.is_some() {
                let root_rect = ui.min_rect();
                let hover_pos = ui.ctx().input(|input| input.pointer.hover_pos());
                if hover_pos
                    .map(|pos| root_rect.contains(pos))
                    .unwrap_or(false)
                    && scope != TreeScope::Templates
                {
                    app.set_drop_target(scope, None, DropIntent::AppendToRoot);
                }
            }
        });
}

fn render_tree_node(
    ui: &mut Ui,
    app: &mut GaoTaiApp,
    node: &FileTreeNode,
    scope: TreeScope,
    depth: usize,
) {
    let is_selected = app.selected_node_id.as_deref() == Some(node.id.as_str());
    let pending = app.pending_drop.as_ref();
    let drop_match = pending.map(|value| {
        value.target_scope == scope && value.target_node_id.as_deref() == Some(node.id.as_str())
    });
    let is_drop_target = drop_match.unwrap_or(false);

    let frame = Frame::default()
        .inner_margin(Margin::same(4))
        .fill(if is_selected {
            Color32::from_rgb(235, 244, 255)
        } else {
            Color32::TRANSPARENT
        })
        .stroke(Stroke::new(
            if is_drop_target { 1.0 } else { 0.0 },
            if is_drop_target {
                Color32::from_rgb(37, 99, 235)
            } else {
                Color32::TRANSPARENT
            },
        ))
        .corner_radius(10.0);

    frame.show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.add_space((depth as f32) * 16.0);
            ui.label(if node.is_folder() {
                if node.is_open {
                    "v"
                } else {
                    ">"
                }
            } else {
                "-"
            });

            let response = ui
                .add(
                    egui::Label::new(RichText::new(&node.name).strong().color(if is_selected {
                        Color32::from_rgb(37, 99, 235)
                    } else {
                        Color32::from_rgb(41, 54, 73)
                    }))
                    .sense(Sense::click_and_drag()),
                )
                .on_hover_text(node.path.clone());

            if response.clicked() {
                app.on_tree_node_click(node.id.clone(), scope);
            }
            if response.double_clicked() {
                app.on_tree_node_double_click(node.id.clone(), scope);
            }
            if response.drag_started() {
                app.begin_drag(node.id.clone(), scope);
            }

            response.context_menu(|ui| {
                if ui.button("收藏节点").clicked() {
                    app.on_context_action(ContextAction::Favorite);
                    ui.close();
                }
                if ui.button("复制路径").clicked() {
                    app.open_context_menu(node.id.clone(), scope);
                    app.on_context_action(ContextAction::CopyPath);
                    ui.close();
                }
                if ui.button("打开文件所在位置").clicked() {
                    app.open_context_menu(node.id.clone(), scope);
                    app.on_context_action(ContextAction::OpenLocation);
                    ui.close();
                }
            });

            let favorite_label = if app.node_is_favorited(node) {
                "取消收藏"
            } else {
                "收藏"
            };
            if ui.small_button(favorite_label).clicked() {
                app.on_toggle_favorite(node.id.clone(), scope);
            }

            if node.is_virtual {
                ui.label(
                    RichText::new("虚拟")
                        .size(11.0)
                        .color(Color32::from_gray(120)),
                );
            }

            if app.drag_state.is_some() {
                let hover_pos = ui.ctx().input(|input| input.pointer.hover_pos());
                if hover_pos
                    .map(|pos| response.rect.contains(pos))
                    .unwrap_or(false)
                {
                    let intent = if node.is_folder() {
                        DropIntent::MountIntoFolder
                    } else {
                        DropIntent::Combine
                    };
                    app.set_drop_target(scope, Some(node.id.clone()), intent);
                }
            }
        });
    });

    if node.is_folder() && node.is_open {
        for child in &node.children {
            render_tree_node(ui, app, child, scope, depth + 1);
        }
    }
}

fn render_action_card(
    ui: &mut Ui,
    title: &str,
    desc: &str,
    enabled: bool,
    emphasize: bool,
) -> egui::Response {
    let fill = if !enabled {
        Color32::from_rgb(242, 244, 247)
    } else if emphasize {
        Color32::from_rgb(37, 99, 235)
    } else {
        Color32::WHITE
    };
    let stroke = if emphasize {
        Stroke::new(1.0, Color32::from_rgb(37, 99, 235))
    } else {
        Stroke::new(1.0, Color32::from_rgb(222, 226, 232))
    };
    let title_color = if emphasize {
        Color32::WHITE
    } else if enabled {
        Color32::from_rgb(40, 54, 73)
    } else {
        Color32::from_gray(160)
    };
    let desc_color = if emphasize {
        Color32::from_rgb(220, 232, 255)
    } else {
        Color32::from_gray(140)
    };

    Frame::default()
        .fill(fill)
        .stroke(stroke)
        .corner_radius(12.0)
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            ui.set_width(170.0);
            ui.set_height(72.0);
            ui.add_enabled_ui(enabled, |ui| {
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new(title).strong().color(title_color));
                    ui.label(RichText::new(desc).size(11.0).color(desc_color));
                });
            });
        })
        .response
        .interact(Sense::click())
}

fn render_dashboard(ui: &mut Ui, app: &mut GaoTaiApp) {
    ui.vertical(|ui| {
        winui_card().show(ui, |ui| {
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.add_sized(
                        [ui.available_width() - 240.0, 34.0],
                        TextEdit::singleline(&mut app.dashboard_filters.keyword)
                            .hint_text("输入项目关键字搜索全局数据..."),
                    );
                    if ui.button("重置").clicked() {
                        app.on_reset();
                    }
                    if ui.button("执行搜索").clicked() {
                        app.on_search();
                    }
                    if ui.button("导出").clicked() {
                        app.on_export();
                    }
                });
                ui.add_space(10.0);
                egui::Grid::new("dashboard_filters_grid")
                    .num_columns(3)
                    .spacing(Vec2::new(16.0, 10.0))
                    .show(ui, |ui| {
                        render_multi_filter(
                            ui,
                            "年度",
                            &mut app.dashboard_filters.years,
                            &app.filter_options.years,
                        );
                        render_multi_filter(
                            ui,
                            "项目类别",
                            &mut app.dashboard_filters.categories,
                            &app.filter_options.categories,
                        );
                        render_text_filter(ui, "项目名称", &mut app.dashboard_filters.project_name);
                        ui.end_row();
                        render_multi_filter(
                            ui,
                            "项目进度",
                            &mut app.dashboard_filters.progresses,
                            &app.filter_options.progresses,
                        );
                        render_text_filter(ui, "企业名称", &mut app.dashboard_filters.enterprise);
                        render_multi_filter(
                            ui,
                            "区镇",
                            &mut app.dashboard_filters.districts,
                            &app.filter_options.districts,
                        );
                    });
            });
        });

        ui.add_space(10.0);

        winui_card().show(ui, |ui| {
            ScrollArea::vertical()
                .id_salt("dashboard_table_scroll")
                .max_height(560.0)
                .show(ui, |ui| {
                    egui::Grid::new("dashboard_table")
                        .striped(true)
                        .num_columns(6)
                        .spacing(Vec2::new(14.0, 10.0))
                        .show(ui, |ui| {
                            table_header(ui);
                            ui.end_row();

                            for (index, row) in app.current_page_rows().iter().enumerate() {
                                render_table_row(ui, app, row, index);
                                ui.end_row();
                            }
                        });
                });
            ui.separator();
            ui.horizontal(|ui| {
                ui.label(format!("共计 {} 条数据记录", app.total_record_count));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .add_enabled(
                            app.page_number < app.total_pages(),
                            egui::Button::new("下一页"),
                        )
                        .clicked()
                    {
                        app.on_page_change(app.page_number + 1, app.page_size);
                    }
                    ui.label(format!("第 {} / {} 页", app.page_number, app.total_pages()));
                    if ui
                        .add_enabled(app.page_number > 1, egui::Button::new("上一页"))
                        .clicked()
                    {
                        app.on_page_change(app.page_number - 1, app.page_size);
                    }
                });
            });
        });
    });
}

fn render_multi_filter(ui: &mut Ui, label: &str, selected: &mut Vec<String>, options: &[String]) {
    ui.vertical(|ui| {
        ui.label(
            RichText::new(label)
                .size(12.0)
                .strong()
                .color(Color32::from_gray(128)),
        );
        egui::ComboBox::from_id_salt(label)
            .width(180.0)
            .selected_text(if selected.is_empty() {
                format!("全部{}", label)
            } else {
                selected.join(" / ")
            })
            .show_ui(ui, |ui| {
                for option in options {
                    let mut checked = selected.contains(option);
                    if ui.checkbox(&mut checked, option).changed() {
                        if checked {
                            selected.push(option.clone());
                            selected.sort();
                            selected.dedup();
                        } else {
                            selected.retain(|value| value != option);
                        }
                    }
                }
            });
    });
}

fn render_text_filter(ui: &mut Ui, label: &str, value: &mut String) {
    ui.vertical(|ui| {
        ui.label(
            RichText::new(label)
                .size(12.0)
                .strong()
                .color(Color32::from_gray(128)),
        );
        ui.add_sized([180.0, 34.0], TextEdit::singleline(value));
    });
}

fn table_header(ui: &mut Ui) {
    ui.label(RichText::new("#").strong().color(Color32::from_gray(120)));
    ui.label(
        RichText::new("年度 / 区镇")
            .strong()
            .color(Color32::from_gray(120)),
    );
    ui.label(
        RichText::new("项目类别")
            .strong()
            .color(Color32::from_gray(120)),
    );
    ui.label(
        RichText::new("项目名称 / 企业名称")
            .strong()
            .color(Color32::from_gray(120)),
    );
    ui.label(
        RichText::new("项目进度")
            .strong()
            .color(Color32::from_gray(120)),
    );
    ui.label(
        RichText::new("操作管理")
            .strong()
            .color(Color32::from_gray(120)),
    );
}

fn render_table_row(ui: &mut Ui, app: &mut GaoTaiApp, row: &DashboardRow, index: usize) {
    let absolute_index = (app.page_number - 1) * app.page_size + index + 1;
    ui.label(absolute_index.to_string());
    ui.label(format!("{}\n{}", row.year, row.district));
    ui.label(&row.category);
    ui.label(format!("{}\n{}", row.name, row.enterprise));
    ui.label(&row.progress);
    ui.horizontal(|ui| {
        if ui.button("详情").clicked() {
            app.on_view_item(row.id);
        }
        if ui.button("修改").clicked() {
            app.on_edit_item(row.id);
        }
    });
}

fn render_todo(ui: &mut Ui) {
    winui_card().show(ui, |ui| {
        ui.set_min_height(680.0);
        ui.centered_and_justified(|ui| {
            ui.label(RichText::new("其他页面下阶段继续开发").color(Color32::from_gray(128)));
        });
    });
}

fn section_title(ui: &mut Ui, text: &str) {
    ui.label(
        RichText::new(text)
            .size(11.0)
            .strong()
            .color(Color32::from_gray(128)),
    );
}

fn winui_card() -> Frame {
    Frame::default()
        .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 245))
        .stroke(Stroke::new(1.0, Color32::from_rgb(222, 226, 232)))
        .corner_radius(CornerRadius::same(16))
        .inner_margin(Margin::same(14))
}
