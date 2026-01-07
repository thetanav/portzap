use anyhow::Result;
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    terminal::{disable_raw_mode, enable_raw_mode},
};
use fuzzy_matcher::skim::SkimMatcherV2;
use fuzzy_matcher::FuzzyMatcher;
use procfs::net::TcpNetEntry;
use procfs::process::Process;
use ratatui::{
    prelude::*,
    widgets::{
        Block, Borders, Cell, Clear, HighlightSpacing, Paragraph, Row, Table, TableState, Wrap,
    },
    TerminalOptions, Viewport,
};
use std::{collections::HashMap, io, time::Duration, process::Command};

#[derive(Clone)]
struct PortRow {
    proto: String,
    local_address: String,
    port: u16,
    pid: Option<i32>,
    name: String,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum SortColumn {
    Port,
    Pid,
    Name,
}

impl SortColumn {
    fn next(&self) -> Self {
        match self {
            Self::Port => Self::Pid,
            Self::Pid => Self::Name,
            Self::Name => Self::Port,
        }
    }
}

struct App {
    state: TableState,
    all_items: Vec<PortRow>,
    filtered_indices: Vec<usize>,
    should_quit: bool,
    show_system_ports: bool,
    confirm_kill: Option<i32>,
    search_query: String,
    is_searching: bool,
    matcher: SkimMatcherV2,
    sort_col: SortColumn,
}

impl App {
    fn new() -> Self {
        let mut app = Self {
            state: TableState::default(),
            all_items: Vec::new(),
            filtered_indices: Vec::new(),
            should_quit: false,
            show_system_ports: false,
            confirm_kill: None,
            search_query: String::new(),
            is_searching: false,
            matcher: SkimMatcherV2::default(),
            sort_col: SortColumn::Port,
        };
        app.refresh();
        app
    }

    fn refresh(&mut self) {
        self.all_items = fetch_ports(self.show_system_ports);
        self.update_search();
    }

    fn update_search(&mut self) {
        if self.search_query.is_empty() {
            self.filtered_indices = (0..self.all_items.len()).collect();
            // Apply sort
            self.filtered_indices.sort_by(|a, b| {
                let item_a = &self.all_items[*a];
                let item_b = &self.all_items[*b];
                match self.sort_col {
                    SortColumn::Port => item_a.port.cmp(&item_b.port),
                    SortColumn::Pid => item_a.pid.unwrap_or(0).cmp(&item_b.pid.unwrap_or(0)),
                    SortColumn::Name => item_a.name.cmp(&item_b.name),
                }
            });
        } else {
            let mut scored_indices: Vec<(i64, usize)> = self
                .all_items
                .iter()
                .enumerate()
                .filter_map(|(idx, item)| {
                    let haystack = format!(
                        "{} {} {} {}",
                        item.name,
                        item.port,
                        item.pid.unwrap_or(0),
                        item.proto
                    );
                    self.matcher
                        .fuzzy_match(&haystack, &self.search_query)
                        .map(|score| (score, idx))
                })
                .collect();

            scored_indices.sort_by(|a, b| b.0.cmp(&a.0));
            self.filtered_indices = scored_indices.into_iter().map(|(_, idx)| idx).collect();
        }

        if self.filtered_indices.is_empty() {
            self.state.select(None);
        } else if let Some(sel) = self.state.selected() {
            if sel >= self.filtered_indices.len() {
                self.state.select(Some(self.filtered_indices.len() - 1));
            }
        } else {
            self.state.select(Some(0));
        }
    }

    pub fn toggle_sort(&mut self) {
        self.sort_col = self.sort_col.next();
        self.update_search(); // Re-sort
    }

    pub fn toggle_system_ports(&mut self) {
        self.show_system_ports = !self.show_system_ports;
        self.refresh();
    }

    pub fn next(&mut self) {
        if self.filtered_indices.is_empty() {
            return;
        }
        let i = match self.state.selected() {
            Some(i) => {
                if i >= self.filtered_indices.len().saturating_sub(1) {
                    0
                } else {
                    i + 1
                }
            }
            None => 0,
        };
        self.state.select(Some(i));
    }

    pub fn previous(&mut self) {
        if self.filtered_indices.is_empty() {
            return;
        }
        let i = match self.state.selected() {
            Some(i) => {
                if i == 0 {
                    self.filtered_indices.len().saturating_sub(1)
                } else {
                    i - 1
                }
            }
            None => 0,
        };
        self.state.select(Some(i));
    }

    pub fn request_kill(&mut self) {
        if let Some(idx) = self.state.selected() {
            if let Some(real_idx) = self.filtered_indices.get(idx) {
                if let Some(item) = self.all_items.get(*real_idx) {
                     if let Some(pid_val) = item.pid {
                        if item.port < 1024 {
                            self.confirm_kill = Some(pid_val);
                        } else {
                            self.kill_process(pid_val);
                        }
                    }
                }
            }
        }
    }

    pub fn confirm_kill_action(&mut self, confirm: bool) {
        if confirm {
            if let Some(pid) = self.confirm_kill {
                self.kill_process(pid);
            }
        }
        self.confirm_kill = None;
    }

    fn kill_process(&mut self, pid_val: i32) {
        // Use system kill command
        let _ = Command::new("kill")
            .arg(pid_val.to_string())
            .output();
            
        std::thread::sleep(Duration::from_millis(100));
        self.refresh();
    }

    fn on_key(&mut self, key: KeyCode) {
        if self.confirm_kill.is_some() {
            match key {
                KeyCode::Char('y') | KeyCode::Enter => self.confirm_kill_action(true),
                KeyCode::Char('n') | KeyCode::Esc => self.confirm_kill_action(false),
                _ => {}
            }
            return;
        }

        if self.is_searching {
            match key {
                KeyCode::Esc => {
                    self.is_searching = false;
                    self.search_query.clear();
                    self.update_search();
                }
                KeyCode::Enter => {
                    self.is_searching = false;
                }
                KeyCode::Backspace => {
                    self.search_query.pop();
                    self.update_search();
                }
                KeyCode::Char(c) => {
                    self.search_query.push(c);
                    self.update_search();
                }
                _ => {}
            }
        } else {
            match key {
                KeyCode::Char('q') | KeyCode::Esc => self.should_quit = true,
                KeyCode::Char('d') => self.request_kill(),
                KeyCode::Char('r') => self.refresh(),
                KeyCode::Char('s') => self.toggle_system_ports(),
                KeyCode::Tab => self.toggle_sort(),
                KeyCode::Char('/') => {
                    self.is_searching = true;
                    self.search_query.clear();
                    self.update_search();
                }
                KeyCode::Down => self.next(),
                KeyCode::Up => self.previous(),
                _ => {}
            }
        }
    }
}

fn fetch_ports(show_system_ports: bool) -> Vec<PortRow> {
    let mut inode_map: HashMap<u64, i32> = HashMap::new();

    if let Ok(procs) = procfs::process::all_processes() {
        for p_res in procs {
            if let Ok(p) = p_res {
                if let Ok(fds) = p.fd() {
                    for fd_res in fds {
                        if let Ok(fd) = fd_res {
                            if let procfs::process::FDTarget::Socket(inode) = fd.target {
                                inode_map.insert(inode, p.pid);
                            }
                        }
                    }
                }
            }
        }
    }

    let mut rows = Vec::new();

    if let Ok(tcp) = procfs::net::tcp() {
        for entry in tcp {
            if entry.state == procfs::net::TcpState::Listen {
                let local = entry.local_address;
                if show_system_ports || local.port() >= 1024 {
                    add_row(&entry, &inode_map, &mut rows, "TCP");
                }
            }
        }
    }

    if let Ok(tcp6) = procfs::net::tcp6() {
        for entry in tcp6 {
            if entry.state == procfs::net::TcpState::Listen {
                let local = entry.local_address;
                if show_system_ports || local.port() >= 1024 {
                    add_row(&entry, &inode_map, &mut rows, "TCP6");
                }
            }
        }
    }

    // Default sort by port is handled by app sorting now, but fetching order helps.
    // rows.sort_by_key(|k| k.port);
    rows
}

fn add_row(
    entry: &TcpNetEntry,
    inode_map: &HashMap<u64, i32>,
    rows: &mut Vec<PortRow>,
    proto: &str,
) {
    let local = entry.local_address;
    let port = local.port();
    let inode = entry.inode;
    let pid = inode_map.get(&inode).copied();

    let name = if let Some(p) = pid {
        if let Ok(proc) = Process::new(p) {
             proc.stat().map(|s| s.comm).unwrap_or_else(|_| "???".to_string())
        } else {
            "???".to_string()
        }
    } else {
        "-".to_string()
    };

    rows.push(PortRow {
        proto: proto.to_string(),
        local_address: local.to_string(),
        port,
        pid,
        name,
    });
}

fn main() -> Result<()> {
    enable_raw_mode()?;
    let stdout = io::stdout();
    let backend = CrosstermBackend::new(stdout);

    let terminal_options = TerminalOptions {
        viewport: Viewport::Inline(15),
    };
    let mut terminal = Terminal::with_options(backend, terminal_options)?;

    let mut app = App::new();

    loop {
        terminal.draw(|f| ui(f, &mut app))?;

        if event::poll(Duration::from_millis(500))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    app.on_key(key.code);
                }
            }
        }

        if app.should_quit {
            break;
        }
    }

    disable_raw_mode()?;
    terminal.show_cursor()?;
    println!();

    Ok(())
}

fn ui(f: &mut Frame, app: &mut App) {
    let rects = Layout::default()
        .constraints([Constraint::Min(0)].as_ref())
        .split(f.area());

    let header_style = Style::default()
        .fg(Color::Yellow)
        .add_modifier(Modifier::BOLD);
    let selected_style = Style::default().add_modifier(Modifier::REVERSED);

    let rows: Vec<Row> = app
        .filtered_indices
        .iter()
        .map(|&idx| {
            let item = &app.all_items[idx];
            let pid_str = item
                .pid
                .map(|p| p.to_string())
                .unwrap_or_else(|| "-".to_string());
            Row::new(vec![
                Cell::from(&item.name[..]),
                Cell::from(item.port.to_string()),
                Cell::from(pid_str),
                Cell::from(&item.proto[..]),
                Cell::from(&item.local_address[..]),
            ])
        })
        .collect();

    let widths = [
        Constraint::Percentage(20), // Name
        Constraint::Percentage(10), // Port
        Constraint::Percentage(10), // PID
        Constraint::Percentage(10), // Proto
        Constraint::Percentage(50), // Address
    ];

    let base_title = format!(
        " PortZap (/: Search, d: Kill, r: Refresh, s: Sys[{}], Tab: Sort[{:?}], q/Esc: Quit) ",
        if app.show_system_ports {
            "Show"
        } else {
            "Hide"
        },
        app.sort_col
    );

    let title = if app.is_searching {
        format!(" Search: {}_ ", app.search_query)
    } else if !app.search_query.is_empty() {
        format!("{} [Filt: {}]", base_title, app.search_query)
    } else {
        base_title
    };

    let t = Table::new(rows, widths)
        .header(
            Row::new(vec!["Name", "Port", "PID", "Proto", "Address"])
                .style(header_style)
                .bottom_margin(1),
        )
        .block(Block::default().borders(Borders::ALL).title(title))
        .row_highlight_style(selected_style)
        .highlight_spacing(HighlightSpacing::Always);

    f.render_stateful_widget(t, rects[0], &mut app.state);

    if let Some(pid) = app.confirm_kill {
        let area = centered_rect(60, 20, f.area());
        f.render_widget(Clear, area);

        let block = Block::default()
            .title(" Confirm Kill ")
            .borders(Borders::ALL)
            .style(Style::default().bg(Color::Red).fg(Color::White));

        let text = format!("Are you sure you want to kill process PID {}? (y/n)", pid);
        let p = Paragraph::new(text)
            .block(block)
            .alignment(Alignment::Center)
            .wrap(Wrap { trim: true });

        f.render_widget(p, area);
    }
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}
