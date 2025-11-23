use gpui::{prelude::*, Size, *};
use gpui_component::{button::*, *};
use std::fs;
use std::path::{Path, PathBuf};
use chrono::{DateTime, Local};

// File entry model
#[derive(Clone, Debug)]
pub struct FileEntry {
    pub name: String,
    pub path: PathBuf,
    pub is_dir: bool,
    pub size: u64,
    pub modified: String,
}

impl FileEntry {
    fn from_path(path: &Path) -> Option<Self> {
        let metadata = fs::metadata(path).ok()?;
        let name = path.file_name()?.to_string_lossy().to_string();
        let is_dir = metadata.is_dir();
        let size = metadata.len();

        let modified = metadata.modified()
            .ok()
            .and_then(|time| {
                let datetime: DateTime<Local> = time.into();
                Some(datetime.format("%Y-%m-%d %H:%M:%S").to_string())
            })
            .unwrap_or_else(|| "Unknown".to_string());

        Some(FileEntry {
            name,
            path: path.to_path_buf(),
            is_dir,
            size,
            modified,
        })
    }
}

// Main file explorer view
struct FileExplorer {
    path: PathBuf,
    items: Vec<FileEntry>,
    selected_item: Option<usize>,
    hovered_item: Option<PathBuf>,
}

impl FileExplorer {
    fn new() -> Self {
        let current_path = std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("C:\\"));

        let mut explorer = FileExplorer {
            path: current_path.clone(),
            items: Vec::new(),
            selected_item: None,
            hovered_item: None,
        };

        explorer.load_directory(&current_path);
        explorer
    }

    fn load_directory(&mut self, path: &Path) {
        self.items.clear();
        self.selected_item = None;

        // Add parent directory entry if not at root
        if let Some(parent) = path.parent() {
            if let Some(entry) = FileEntry::from_path(parent) {
                let mut parent_entry = entry;
                parent_entry.name = "..".to_string();
                self.items.push(parent_entry);
            }
        }

        // Load directory entries
        if let Ok(entries) = fs::read_dir(path) {
            let mut dirs = Vec::new();
            let mut files = Vec::new();

            for entry in entries.flatten() {
                if let Some(file_entry) = FileEntry::from_path(&entry.path()) {
                    if file_entry.is_dir {
                        dirs.push(file_entry);
                    } else {
                        files.push(file_entry);
                    }
                }
            }

            // Sort: directories first, then files
            dirs.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
            files.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));

            self.items.extend(dirs);
            self.items.extend(files);
        }

        self.path = path.to_path_buf();
    }

    fn navigate_to(&mut self, path: &Path) {
        if path.is_dir() {
            self.load_directory(path);
        }
    }

    fn go_up(&mut self) {
        if let Some(parent) = self.path.parent() {
            self.load_directory(&parent.to_path_buf());
        }
    }

    fn format_size(bytes: u64) -> String {
        const KB: u64 = 1024;
        const MB: u64 = KB * 1024;
        const GB: u64 = MB * 1024;

        if bytes >= GB {
            format!("{:.2} GB", bytes as f64 / GB as f64)
        } else if bytes >= MB {
            format!("{:.2} MB", bytes as f64 / MB as f64)
        } else if bytes >= KB {
            format!("{:.2} KB", bytes as f64 / KB as f64)
        } else {
            format!("{} B", bytes)
        }
    }
}

impl Render for FileExplorer {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();

        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(theme.background)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .p_4()
                    .border_b_1()
                    .border_color(theme.border)
                    .child(
                        Button::new("up")
                            .with_variant(ButtonVariant::Ghost)
                            .label("↑ Up")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.go_up();
                                cx.notify();
                            })),
                    )
                    .child(
                        div()
                            .flex_1()
                            .px_4()
                            .py_2()
                            .bg(theme.background)
                            .border_1()
                            .border_color(theme.border)
                            .rounded_md()
                            .child(self.path.display().to_string()),
                    ),
            )
            .child(
                div()
                    .flex()
                    .px_4()
                    .py_2()
                    .bg(theme.background)
                    .border_b_1()
                    .border_color(theme.border)
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(div().w_2_3().child("Name"))
                    .child(div().w_1_6().child("Size"))
                    .child(div().w_1_6().child("Modified")),
            )
            .child(
                div()
                    .flex_1()
                    .overflow_y_hidden()
                    .children(self.items.iter().enumerate().map(|(idx, item)| {
                        let item_clone = item.clone();
                        let is_selected = self.selected_item == Some(idx);
                        let is_hovered = self.hovered_item.as_ref() == Some(&item.path);

                        div()
                            .flex()
                            .items_center()
                            .px_4()
                            .py_3()
                            .border_b_1()
                            .border_color(theme.border)
                            .hover(|style| {
                                if is_hovered {
                                    style.bg(theme.background.lighten(0.1))
                                } else {
                                    style
                                }
                            })
                            .bg(if is_selected {
                                theme.primary.opacity(0.1)
                            } else {
                                theme.background
                            })
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, ev: &MouseDownEvent, _, cx| {
                                    if ev.click_count == 2 {
                                        if item_clone.is_dir {
                                            this.navigate_to(&item_clone.path);
                                        } else {
                                            let _ = opener::open(&item_clone.path);
                                        }
                                    } else {
                                        this.selected_item = Some(idx);
                                        this.hovered_item = Some(item_clone.path.clone());
                                    }
                                    cx.notify();
                                }),
                            )
                            .child(
                                div()
                                    .w_2_3()
                                    .flex()
                                    .gap_2()
                                    .child(if item.is_dir { "📁" } else { "📄" })
                                    .child(item.name.clone()),
                            )
                            .child(div().w_1_6().child(if !item.is_dir {
                                Self::format_size(item.size)
                            } else {
                                String::new()
                            }))
                            .child(div().w_1_6().child(item.modified.clone()))
                    })),
            )
            .child(
                div()
                    .flex()
                    .justify_between()
                    .px_4()
                    .py_2()
                    .border_t_1()
                    .border_color(theme.border)
                    .bg(theme.background)
                    .child(format!("{} items", self.items.len()))
                    .child(
                        if let Some(idx) = self.selected_item {
                            if let Some(file) = self.items.get(idx) {
                                format!("Selected: {}", file.name)
                            } else {
                                String::new()
                            }
                        } else {
                            String::new()
                        },
                    ),
            )
    }
}

fn main() {
    let app = Application::new();
    app.run(move |cx| {
        gpui_component::init(cx);
        cx.spawn(async move |cx| {
            cx.open_window(
                WindowOptions {
                    titlebar: Some(TitlebarOptions {
                        title: Some("File Explorer".into()),
                        ..Default::default()
                    }),
                    window_bounds: Some(WindowBounds::Windowed(Bounds {
                        origin: Point {
                            x: px(100.),
                            y: px(100.),
                        },
                        size: Size {
                            width: px(800.),
                            height: px(600.),
                        },
                    })),
                    ..Default::default()
                },
                |window, cx| {
                    let view = cx.new(|_| FileExplorer::new());
                    cx.new(|cx| Root::new(view, window, cx))
                },
            )
            .unwrap();
        })
        .detach();
    });
}