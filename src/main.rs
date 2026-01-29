mod probability_helper;

use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout, Alignment},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{BarChart, Block, Borders, List, ListItem, Paragraph},
    Terminal,
};
use std::{io::{self, Write}, ops::Index};
use std::fs::File;
use rand::Rng;

use crate::probability_helper::{OCCURENCES, get_probability};

#[derive(Clone)]
pub struct Cell {
    number: u8,
    index: usize,
}

impl Cell {
    pub fn try_new(number: i32) -> Result<Self, &'static str> {
        if number < 2 || number > 12 || number == 7 {
            return Err("Cells must be between 2 to 12, and different to 7");
        }
        Ok(Cell {
            number: number as u8,
            index: (number - 2) as usize
        })
    }
}

#[derive(Clone)]
struct Player {
    name: String,
    cells: Vec<Cell>, // 0 to 6 cells
    expected_numbers: f64,
}

impl Player {
    fn new(name: String) -> Self {
        Player {
            name,
            cells: Vec::new(),
            expected_numbers: 0 as f64
        }
    }

    fn calculate_residual(&self, dice_counts: &[u32; 11], total_rolls: u32) -> f64 {
        return self.cells.iter().map(|cell| {
            let observed = dice_counts[cell.index] as f64;
            let expected = get_probability(cell.index) * total_rolls as f64;
            
            // Return the value for this specific iteration
            (observed - expected)/expected.sqrt()
        }).sum();
    }

    fn calculated_partial_chi_squared(&self, dice_counts: &[u32; 11], total_rolls: u32) -> f64 {
        return self.cells.iter().map(|cell| {
            let observed = dice_counts[cell.index] as f64;
            let expected = get_probability(cell.index) * total_rolls as f64;
            
            // Return the value for this specific iteration
            (observed - expected).powi(2)/expected
        }).sum();
    }

    fn sum_expected_cells(&self, total_rolls: u32) -> f64 {
        return self.cells.iter().map(|cell| {
            return get_probability(cell.index) * total_rolls as f64;
        }).sum();
    }
}

#[derive(Clone)]
struct GameHistoryEntry {
    turn: u32,
    dice_roll: u32,
    player_stats: Vec<PlayerStats>,
    total_rolls: u32,
}

#[derive(Clone)]
struct PlayerStats {
    name: String,
    x_player: f64,
    x_squared: f64,
    sum_expected: f64,
}

struct App {
    players: Vec<Player>,
    current_player: usize,
    input_mode: InputMode,
    input_buffer: String,
    input_field: InputField,
    game_mode: bool,
    dice_counts: [u32; 11], // Index 0 = value 2, Index 10 = value 12
    game_history: Vec<GameHistoryEntry>,
    turn_number: u32,
    last_dice: (u8, u8), // Store the last rolled dice values
}

#[derive(PartialEq)]
enum InputMode {
    EnteringName,
    EnteringCells,
    Viewing,
    GameMode,
}

#[derive(PartialEq)]
enum InputField {
    Name,
    Cell,
}

impl App {
    fn new() -> Self {
        App {
            players: Vec::new(),
            current_player: 0,
            input_mode: InputMode::EnteringName,
            input_buffer: String::new(),
            input_field: InputField::Name,
            game_mode: false,
            dice_counts: [0; 11],
            game_history: Vec::new(),
            turn_number: 0,
            last_dice: (1, 1),
        }
    }

    fn add_player(&mut self) {
        if !self.input_buffer.is_empty() {
            let player = Player::new(self.input_buffer.clone());
            self.players.push(player);
            self.input_buffer.clear();
            self.input_mode = InputMode::EnteringCells;
            self.input_field = InputField::Cell;
        }
    }

    fn add_cell(&mut self) {
        if let Ok(num) = self.input_buffer.parse::<i32>() {
            match Cell::try_new(num) {
                Ok(cell) => {
                    if let Some(player) = self.players.get_mut(self.current_player) {
                        if player.cells.len() < 6 {
                            player.expected_numbers += get_probability(cell.index);
                            player.cells.push(cell);
                            self.input_buffer.clear();
                        }
                    }
                }
                Err(_) => {
                    // Invalid cell number, clear buffer
                    self.input_buffer.clear();
                }
            }
        }
    }

    fn get_current_player(&self) -> Option<&Player> {
        self.players.get(self.current_player)
    }

    fn finish_current_player(&mut self) {
        // Max 6 players (0-5)
        if self.current_player < 5 {
            // Minimum number of player is 2. Until we reach 2 we do not go in viewing mode. 
            self.input_mode = if self.current_player == 0 {
                InputMode::EnteringName
            } else {
                InputMode::Viewing
            };
            self.input_field = InputField::Name;
            self.current_player += 1;
            self.input_buffer.clear();
        } else {
            self.input_mode = InputMode::Viewing;
        }
    }

    fn roll_dice(&mut self) {
        let mut rng = rand::thread_rng();
        let die1 = rng.gen_range(1..=6);
        let die2 = rng.gen_range(1..=6);
        self.last_dice = (die1, die2);
        
        let sum = (die1 + die2) as u32;
        self.add_dice_roll_value(sum);
    }

    fn add_dice_roll(&mut self) {
        if let Ok(num) = self.input_buffer.parse::<u32>() {
            if num >= 2 && num <= 12 {
                self.add_dice_roll_value(num);
                self.input_buffer.clear();
            }
        }
    }

    fn add_dice_roll_value(&mut self, num: u32) {
        let index = (num - 2) as usize;
        self.dice_counts[index] += 1;
        self.turn_number += 1;
        
        // Record history entry
        let total_rolls = self.total_rolls();
        let player_stats: Vec<PlayerStats> = self.players.iter().map(|player| {
            PlayerStats {
                name: player.name.clone(),
                x_player: player.calculate_residual(&self.dice_counts, total_rolls),
                x_squared: player.calculated_partial_chi_squared(&self.dice_counts, total_rolls),
                sum_expected: player.sum_expected_cells(total_rolls),
            }
        }).collect();

        self.game_history.push(GameHistoryEntry {
            turn: self.turn_number,
            dice_roll: num,
            player_stats,
            total_rolls,
        });
    }

    fn undo_last_roll(&mut self) {
        if let Some(last_entry) = self.game_history.pop() {
            // Remove the dice roll from counts
            let index = (last_entry.dice_roll - 2) as usize;
            if self.dice_counts[index] > 0 {
                self.dice_counts[index] -= 1;
            }
            self.turn_number = self.turn_number.saturating_sub(1);
        }
    }

    fn start_game_mode(&mut self) {
        self.game_mode = true;
        self.input_mode = InputMode::GameMode;
        self.input_buffer.clear();
    }

    fn save_history_to_csv(&self) -> io::Result<String> {
        let filename = format!("game_history_{}.csv", 
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs()
        );
        
        let mut file = File::create(&filename)?;
        
        // Write header
        let mut header = String::from("Turn,DiceRoll,TotalRolls");
        for player in &self.players {
            header.push_str(&format!(",{}_X_player,{}_X_squared,{}_SumExpected", 
                player.name, player.name, player.name));
        }
        writeln!(file, "{}", header)?;
        
        // Write data
        for entry in &self.game_history {
            let mut row = format!("{},{},{}", entry.turn, entry.dice_roll, entry.total_rolls);
            for stat in &entry.player_stats {
                row.push_str(&format!(",{:.2},{:.2},{:.2}", 
                    stat.x_player, stat.x_squared, stat.sum_expected));
            }
            writeln!(file, "{}", row)?;
        }
        
        Ok(filename)
    }

    fn total_rolls(&self) -> u32 {
        self.dice_counts.iter().sum()
    }

    fn calculate_chi_squared(&self) -> Option<f64> {
        if self.total_rolls() < 10 {
            return None; // Need sufficient data for meaningful test
        }
        
        let chi_squared = OCCURENCES
            .iter()
            .enumerate()
            .map(|(i, &prob)| {
                let observed = self.dice_counts[i] as f64;
                let expected = (prob / 36.0) * self.total_rolls() as f64;
                
                if expected > 0.0 {
                    // This is the "Signed" luck factor for this specific outcome
                    (observed - expected) / expected.sqrt()
                } else {
                    0.0
                }
            })
            .sum();

        Some(chi_squared)
    }

    fn chi_squared_p_value_approx(&self) -> Option<String> {
        let chi_sq = self.calculate_chi_squared()?;
        
        // Degrees of freedom = 11 categories - 1 = 10
        // Critical values for chi-squared with df=10:
        // p=0.05: 18.307, p=0.01: 23.209, p=0.001: 29.588
        
        let result = if chi_sq < 18.307 {
            format!("χ²={:.2} (p>0.05, distribution looks fair)", chi_sq)
        } else if chi_sq < 23.209 {
            format!("χ²={:.2} (p<0.05, slight deviation)", chi_sq)
        } else if chi_sq < 29.588 {
            format!("χ²={:.2} (p<0.01, notable deviation)", chi_sq)
        } else {
            format!("χ²={:.2} (p<0.001, significant deviation)", chi_sq)
        };

        Some(result)
    }
}

fn main() -> Result<(), io::Error> {
    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Create app state
    let mut app = App::new();

    // Main loop
    let res = run_app(&mut terminal, &mut app);

    // Restore terminal
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    if let Err(err) = res {
        println!("{:?}", err)
    }

    Ok(())
}

fn run_app<B: ratatui::backend::Backend>(
    terminal: &mut Terminal<B>,
    app: &mut App,
) -> io::Result<()> {
    loop {
        terminal.draw(|f| ui(f, app))?;

        if let Event::Key(key) = event::read()? {
            if key.kind == KeyEventKind::Press {
                match app.input_mode {
                    InputMode::EnteringName => match key.code {
                        KeyCode::Enter => {
                            app.add_player();
                        }
                        KeyCode::Char(c) => {
                            app.input_buffer.push(c);
                        }
                        KeyCode::Backspace => {
                            app.input_buffer.pop();
                        }
                        KeyCode::Esc => {
                            return Ok(());
                        }
                        _ => {}
                    },
                    InputMode::EnteringCells => match key.code {
                        KeyCode::Enter => {
                            if !app.input_buffer.is_empty() {
                                app.add_cell();
                            } else if app.get_current_player()
                            .filter(|player| player.cells.len() > 2)
                            .is_none() {
                                app.input_buffer.clear();
                            } else {
                                app.finish_current_player();
                            }
                        }
                        KeyCode::Char(c) if c.is_ascii_digit() || c == '-' => {
                            app.input_buffer.push(c);
                        }
                        KeyCode::Backspace => {
                            app.input_buffer.pop();
                        }
                        KeyCode::Esc => {
                            return Ok(());
                        }
                        _ => {}
                    },
                    InputMode::Viewing => match key.code {
                        KeyCode::Char('q') | KeyCode::Esc => {
                            return Ok(());
                        }
                        KeyCode::Char('n') => {
                            if app.players.len() < 6 {
                                app.current_player = app.players.len();
                                app.input_mode = InputMode::EnteringName;
                                app.input_field = InputField::Name;
                            }
                        }
                        KeyCode::Char('p') => {
                            if app.players.len() >= 2 {
                                app.start_game_mode();
                            }
                        }
                        _ => {}
                    },
                    InputMode::GameMode => match key.code {
                        KeyCode::Enter => {
                            app.add_dice_roll();
                        }
                        KeyCode::Char(' ') => {
                            // Roll dice on spacebar
                            app.roll_dice();
                        }
                        KeyCode::Char(c) if c.is_ascii_digit() => {
                            app.input_buffer.push(c);
                        }
                        KeyCode::Char('s') if app.input_buffer.is_empty() => {
                            // Save CSV when 's' is pressed and input buffer is empty
                            match app.save_history_to_csv() {
                                Ok(filename) => {
                                    // Could show a success message, but for now just continue
                                    // The file will be saved in the current directory
                                }
                                Err(_) => {
                                    // Could show an error message
                                }
                            }
                        }
                        KeyCode::Char('b') if app.input_buffer.is_empty() => {
                            // Undo last roll when 'b' is pressed and input buffer is empty
                            app.undo_last_roll();
                        }
                        KeyCode::Backspace => {
                            app.input_buffer.pop();
                        }
                        KeyCode::Esc => {
                            app.game_mode = false;
                            app.input_mode = InputMode::Viewing;
                            app.input_buffer.clear();
                        }
                        _ => {}
                    },
                }
            }
        }
    }
}

// Function to render a dice face
fn render_dice(value: u8) -> Vec<Line<'static>> {
    match value {
        1 => vec![
            Line::from("┌─────────┐"),
            Line::from("│         │"),
            Line::from("│    ●    │"),
            Line::from("│         │"),
            Line::from("└─────────┘"),
        ],
        2 => vec![
            Line::from("┌─────────┐"),
            Line::from("│  ●      │"),
            Line::from("│         │"),
            Line::from("│      ●  │"),
            Line::from("└─────────┘"),
        ],
        3 => vec![
            Line::from("┌─────────┐"),
            Line::from("│  ●      │"),
            Line::from("│    ●    │"),
            Line::from("│      ●  │"),
            Line::from("└─────────┘"),
        ],
        4 => vec![
            Line::from("┌─────────┐"),
            Line::from("│  ●   ●  │"),
            Line::from("│         │"),
            Line::from("│  ●   ●  │"),
            Line::from("└─────────┘"),
        ],
        5 => vec![
            Line::from("┌─────────┐"),
            Line::from("│  ●   ●  │"),
            Line::from("│    ●    │"),
            Line::from("│  ●   ●  │"),
            Line::from("└─────────┘"),
        ],
        6 => vec![
            Line::from("┌─────────┐"),
            Line::from("│  ●   ●  │"),
            Line::from("│  ●   ●  │"),
            Line::from("│  ●   ●  │"),
            Line::from("└─────────┘"),
        ],
        _ => vec![
            Line::from("┌─────────┐"),
            Line::from("│    ?    │"),
            Line::from("│         │"),
            Line::from("│         │"),
            Line::from("└─────────┘"),
        ],
    }
}

fn ui(f: &mut ratatui::Frame, app: &App) {
    if app.game_mode {
        // Game mode layout - three columns
        let main_chunks = Layout::default()
            .direction(Direction::Vertical)
            .margin(2)
            .constraints([Constraint::Length(3), Constraint::Min(10), Constraint::Length(3)].as_ref())
            .split(f.area());

        // Title
        let title = Paragraph::new("Game Mode - Dice Roll Tracker (Press ESC to exit game mode)")
            .style(Style::default().fg(Color::Cyan))
            .block(Block::default().borders(Borders::ALL));
        f.render_widget(title, main_chunks[0]);

        // Split middle section into three columns
        let columns = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Percentage(25), // Players
                Constraint::Percentage(50), // Bar chart
                Constraint::Percentage(25), // Dice
            ].as_ref())
            .split(main_chunks[1]);

        // Left column - Players list
        let total_rolls = app.total_rolls();
        let player_items: Vec<ListItem> = app
            .players
            .iter()
            .map(|player| {
                let cells_str = player
                    .cells
                    .iter()
                    .map(|c| c.number.to_string())
                    .collect::<Vec<_>>()
                    .join(", ");
                
                let x_player = player.calculate_residual(&app.dice_counts, total_rolls);
                let x_squared = player.calculated_partial_chi_squared(&app.dice_counts, total_rolls);
                let sum_expected = player.expected_numbers;
                
                let content = vec![
                    Line::from(vec![
                        Span::styled(
                            format!("Player: {}", player.name),
                            Style::default().fg(Color::Green).add_modifier(Modifier::BOLD),
                        ),
                    ]),
                    Line::from(vec![
                        Span::styled("Cells: ", Style::default().fg(Color::White)),
                        Span::styled(cells_str, Style::default().fg(Color::Cyan)),
                    ]),
                    Line::from(vec![
                        Span::styled("X_player: ", Style::default().fg(Color::White)),
                        Span::styled(
                            format!("{:.2}", x_player),
                            Style::default().fg(Color::Magenta).add_modifier(Modifier::BOLD),
                        ),
                    ]),
                    Line::from(vec![
                        Span::styled("X²: ", Style::default().fg(Color::White)),
                        Span::styled(
                            format!("{:.2}", x_squared),
                            Style::default().fg(Color::Yellow),
                        ),
                    ]),
                    Line::from(vec![
                        Span::styled("Sum Expected: ", Style::default().fg(Color::White)),
                        Span::styled(
                            format!("{:.2}", sum_expected),
                            Style::default().fg(Color::Blue),
                        ),
                    ]),
                    Line::from(""),
                ];
                
                ListItem::new(content)
            })
            .collect();

        let players_list = List::new(player_items)
            .block(Block::default().borders(Borders::ALL).title("Players"));
        f.render_widget(players_list, columns[0]);

        // Middle column - Bar chart for dice rolls
        let data: Vec<(&str, u64)> = vec![
            ("2", app.dice_counts[0] as u64),
            ("3", app.dice_counts[1] as u64),
            ("4", app.dice_counts[2] as u64),
            ("5", app.dice_counts[3] as u64),
            ("6", app.dice_counts[4] as u64),
            ("7", app.dice_counts[5] as u64),
            ("8", app.dice_counts[6] as u64),
            ("9", app.dice_counts[7] as u64),
            ("10", app.dice_counts[8] as u64),
            ("11", app.dice_counts[9] as u64),
            ("12", app.dice_counts[10] as u64),
        ];

        let max_count = *app.dice_counts.iter().max().unwrap_or(&0);
        let y_max = if max_count > 0 { max_count } else { 10 };

        let barchart = BarChart::default()
            .block(Block::default().title("Dice Roll Distribution").borders(Borders::ALL))
            .data(&data)
            .bar_width(5)
            .bar_gap(1)
            .bar_style(Style::default().fg(Color::Green))
            .value_style(Style::default().fg(Color::White).bg(Color::Green))
            .max(y_max as u64);
        
        f.render_widget(barchart, columns[1]);

        // Right column - Dice display
        let dice_area = columns[2];
        
        // Split dice area vertically for two dice
        let dice_chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(7),  // Die 1
                Constraint::Length(1),  // Spacing
                Constraint::Length(7),  // Die 2
                Constraint::Min(1),     // Rest
            ].as_ref())
            .split(dice_area);

        // Render first die
        let die1_lines = render_dice(app.last_dice.0);
        let die1 = Paragraph::new(die1_lines)
            .style(Style::default().fg(Color::White))
            .alignment(Alignment::Center)
            .block(Block::default().borders(Borders::ALL).title("Die 1"));
        f.render_widget(die1, dice_chunks[0]);

        // Render second die
        let die2_lines = render_dice(app.last_dice.1);
        let die2 = Paragraph::new(die2_lines)
            .style(Style::default().fg(Color::White))
            .alignment(Alignment::Center)
            .block(Block::default().borders(Borders::ALL).title("Die 2"));
        f.render_widget(die2, dice_chunks[2]);

        // Show sum
        let sum = app.last_dice.0 + app.last_dice.1;
        let sum_text = Paragraph::new(format!("Sum: {}", sum))
            .style(Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD))
            .alignment(Alignment::Center);
        f.render_widget(sum_text, dice_chunks[3]);

        // Input area with chi-squared test
        let chi_squared_info = app.chi_squared_p_value_approx()
            .unwrap_or_else(|| "Need 10+ rolls for χ² test".to_string());
        
        let input_text = format!(
            "Enter: {} | Rolls: {} | {} | SPACE:roll 's':save 'b':undo",
            app.input_buffer,
            app.total_rolls(),
            chi_squared_info
        );
        let input = Paragraph::new(input_text)
            .style(Style::default().fg(Color::Yellow))
            .block(Block::default().borders(Borders::ALL).title("Input"));
        f.render_widget(input, main_chunks[2]);
    } else {
        // Regular player tracking layout
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .margin(2)
            .constraints([Constraint::Length(3), Constraint::Min(10), Constraint::Length(3)].as_ref())
            .split(f.area());

        // Title
        let title = Paragraph::new("Player Tracker (Press ESC to quit)")
            .style(Style::default().fg(Color::Cyan))
            .block(Block::default().borders(Borders::ALL));
        f.render_widget(title, chunks[0]);

        // Input area
        let input_text = match app.input_mode {
            InputMode::EnteringName => {
                format!("Enter player {} name: {}", app.current_player + 1, app.input_buffer)
            }
            InputMode::EnteringCells => {
                let player = &app.players[app.current_player];
                format!(
                    "Enter cells for {} ({}/6) [2-12 except 7]: {}",
                    player.name,
                    player.cells.len(),
                    app.input_buffer
                )
            }
            InputMode::Viewing => {
                if app.players.len() >= 2 {
                    "Press 'n' to add another player, 'p' for game mode, or 'q' to quit".to_string()
                } else {
                    "Press 'n' to add another player or 'q' to quit (need 2+ players for game mode)".to_string()
                }
            },
            InputMode::GameMode => "".to_string(), // Should not reach here
        };

        let input = Paragraph::new(input_text)
            .style(Style::default().fg(Color::Yellow))
            .block(Block::default().borders(Borders::ALL).title("Input"));
        f.render_widget(input, chunks[2]);

        // Players list
        let total_rolls = app.total_rolls();
        let player_items: Vec<ListItem> = app
            .players
            .iter()
            .map(|player| {
                let cells_str = player
                    .cells
                    .iter()
                    .map(|c| c.number.to_string())
                    .collect::<Vec<_>>()
                    .join(", ");
                
                let x_player = player.calculate_residual(&app.dice_counts, total_rolls);
                let x_squared = player.calculated_partial_chi_squared(&app.dice_counts, total_rolls);
                let sum_expected = player.expected_numbers;
                
                let content = vec![
                    Line::from(vec![
                        Span::styled(
                            format!("Player: {}", player.name),
                            Style::default().fg(Color::Green).add_modifier(Modifier::BOLD),
                        ),
                    ]),
                    Line::from(vec![
                        Span::styled("Cells: ", Style::default().fg(Color::White)),
                        Span::styled(cells_str, Style::default().fg(Color::Cyan)),
                    ]),
                    Line::from(vec![
                        Span::styled("X_player: ", Style::default().fg(Color::White)),
                        Span::styled(
                            format!("{:.2}", x_player),
                            Style::default().fg(Color::Magenta).add_modifier(Modifier::BOLD),
                        ),
                    ]),
                    Line::from(vec![
                        Span::styled("X²: ", Style::default().fg(Color::White)),
                        Span::styled(
                            format!("{:.2}", x_squared),
                            Style::default().fg(Color::Yellow),
                        ),
                    ]),
                    Line::from(vec![
                        Span::styled("Sum Expected: ", Style::default().fg(Color::White)),
                        Span::styled(
                            format!("{:.2}", sum_expected),
                            Style::default().fg(Color::Blue),
                        ),
                    ]),
                    Line::from(""),
                ];
                
                ListItem::new(content)
            })
            .collect();

        let players_list = List::new(player_items)
            .block(Block::default().borders(Borders::ALL).title("Players"));
        f.render_widget(players_list, chunks[1]);
    }
}
