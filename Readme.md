# Player Tracker

A Rust terminal UI application using Ratatui to track players and their numbers.

## Features

- Track 0-4 players
- Each player has a name and 0-6 **cells** (numbers 2-12, excluding 7)
- Display player info in a structured format:
  - Player name
  - Cells (chosen numbers)
  - **X_player**: Sum of (Observed - Expected) for each player's cells
  - **X²**: Sum of (Observed - Expected)² for each player's cells
  - **Sum Expected**: Sum of expected values for each player's cells
- **Game Mode**: Track dice rolls (2-12) with a live bar chart showing distribution
  - **Virtual Dice Roller**: Press SPACE to roll two dice automatically
  - **Visual Dice Display**: See ASCII art dice showing the last roll
  - **Undo Feature**: Press 'b' to remove incorrect rolls from history
  - Automatic Y-axis scaling based on data
  - Chi-squared goodness-of-fit test comparing observed rolls to theoretical 2d6 distribution
  - Statistical significance indicators (p-values) to detect biased dice
  - Real-time X_player, X², and Sum Expected calculations for each player based on their cells
  - **History tracking**: Records every turn with all player statistics
  - **CSV export**: Save complete game history with 's' key

## Setup

1. Make sure you have Rust installed. If not, install it:
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. Navigate to the project directory:
   ```bash
   cd player_tracker
   ```

3. Build the project:
   ```bash
   cargo build
   ```

4. Run the application:
   ```bash
   cargo run
   ```

## Usage

### Player Setup Mode

1. **Enter Player Name**: Type the player's name and press Enter
2. **Enter Cells**: Type numbers (2-12, excluding 7) representing your chosen cells. Enter 0-6 cells total, pressing Enter after each
   - Valid cells: 2, 3, 4, 5, 6, 8, 9, 10, 11, 12
   - Invalid: 7 (cannot be chosen as a cell)
3. **Finish Player**: Press Enter without typing a number to move to the next player
4. **Add More Players**: When viewing, press 'n' to add another player (up to 4 total)

### Game Mode

5. **Start Game Mode**: Press 'p' when viewing players to enter game mode
6. **Track Dice Rolls**: 
   - **Press SPACE** to roll two virtual dice and automatically record the result
   - OR manually enter numbers 2-12 and press Enter to record each roll
7. **View Distribution**: See a bar chart showing how many times each number has been rolled
8. **Dice Visualization**: See two animated dice displaying the last roll and their sum
9. **Undo Roll**: Press 'b' to remove the last roll from history
10. **Save History**: Press 's' to export game history to CSV file
11. **Exit Game Mode**: Press ESC to return to player view

### General

- **Quit**: Press ESC or 'q' (when viewing) to exit the application

## Customization

The `Cell` struct validates that only numbers 2-12 (excluding 7) can be chosen. You can modify this validation in the `Cell::try_new()` method if needed.

The `calculated_value()` method in the `Player` struct computes X_player as the sum of (Observed - Expected) for each cell. This tracks how well a player's chosen cells are performing relative to the theoretical 2d6 distribution.

## Project Structure

- `Cargo.toml`: Dependencies (ratatui, crossterm)
- `src/main.rs`: Main application code with Player struct and UI

## Chi-Squared Test Explanation

The application automatically calculates a **chi-squared goodness-of-fit test** to determine if your dice rolls match the expected distribution for two fair six-sided dice (2d6).

**How it works:**
- The theoretical probability for rolling each sum (2-12) with 2d6 follows a triangular distribution
- For example: rolling a 7 has probability 6/36 (16.67%), while rolling a 2 has probability 1/36 (2.78%)
- The test compares your observed frequencies to these expected frequencies
- Degrees of freedom = 10 (11 possible outcomes - 1)

**Interpreting results:**
- **χ² < 18.31 (p > 0.05)**: Distribution looks fair - rolls match expected pattern
- **χ² ≈ 18-23 (p < 0.05)**: Slight deviation - might be random variance
- **χ² ≈ 23-30 (p < 0.01)**: Notable deviation - unusual pattern detected
- **χ² > 30 (p < 0.001)**: Significant deviation - dice may be biased

The test requires at least 10 rolls to provide meaningful results. More rolls = more reliable test.

## X_player Calculation

Each player's **X_player** value represents how well their chosen cells are performing relative to expected frequencies:

**Formula:**
```
X_player = Σ (Observed_cell - Expected_cell) for all cells owned by the player
```

**What it means:**
- **Positive X_player**: Your cells are being rolled MORE than expected (you're winning!)
- **Negative X_player**: Your cells are being rolled LESS than expected (you're losing)
- **Near zero**: Results match expectations (fair distribution)

**Example:**
If a player owns cells 5 and 6, and we've rolled 36 times:
- Cell 5: Expected = 4 rolls (4/36), Observed = 6 rolls → Difference = +2
- Cell 6: Expected = 5 rolls (5/36), Observed = 3 rolls → Difference = -2
- X_player = (+2) + (-2) = 0

The X_player value updates in real-time as dice are rolled, showing which player's strategy is performing best.

## X² (X-Squared) Calculation

The **X²** value is similar to X_player but uses squared differences, giving more weight to larger deviations:

**Formula:**
```
X² = Σ (Observed_cell - Expected_cell)² for all cells owned by the player
```

**What it means:**
- Higher X² indicates larger deviations from expected values (regardless of direction)
- Useful for identifying variance in performance
- Does not distinguish between positive and negative deviations

## Sum Expected Calculation

**Sum Expected** shows the total number of times you would expect all of your cells to be rolled, based on theoretical probabilities:

**Formula:**
```
Sum Expected = Σ Expected_cell for all cells owned by the player
```

**What it means:**
- Indicates the baseline performance for your cell selection
- If you own more probable cells (like 6, 8), your sum expected will be higher
- Compare actual rolls to this value to see if you're above or below expectations

## CSV Export Format

The exported CSV file includes one row per turn with the following columns:
- **Turn**: Turn number (1, 2, 3, ...)
- **DiceRoll**: The dice value that was rolled (2-12)
- **TotalRolls**: Total number of rolls so far
- **For each player**:
  - `PlayerName_X_player`: X_player value at this turn
  - `PlayerName_X_squared`: X² value at this turn
  - `PlayerName_SumExpected`: Sum Expected value at this turn

This allows you to analyze game progression over time and track how each player's statistics evolved.
