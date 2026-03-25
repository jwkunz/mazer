# Mazer

Mazer is a small terminal game where you solve a randomly generated maze using
the arrow keys.

The game is designed to be simple:

- Start the game.
- Move through the maze.
- Reach the exit as fast as you can.
- Start a new game or exit when you win.

This guide assumes you may be completely new to GitHub and command-line apps.

## What You Need

To play Mazer, you need:

- A Windows, macOS, or Linux computer
- A keyboard with arrow keys
- A terminal or command prompt

You do not need to know Rust or Git to play a released version of the game.

## Downloading the Game from GitHub

GitHub is a website where software projects are stored.

To download Mazer:

1. Open your web browser.
2. Go to [the Mazer GitHub page](https://github.com/jwkunz/mazer).
3. Near the right side of the page, find the **Releases** section.
4. Click the latest release version, such as `v1.0.0`.
5. Under **Assets**, download the file that matches your computer:
6. `mazer-linux-amd64` for Linux
7. `mazer-macos-amd64` for macOS
8. `mazer-windows-amd64.exe` for Windows

If you do not see a release yet, the release build may still be running on
GitHub Actions. Refresh the page after a few minutes.

## Installing on Windows

1. Download `mazer-windows-amd64.exe`.
2. Rename it to `mazer.exe` if you want a shorter name.
3. Move it somewhere easy to find, such as your Desktop or Downloads folder.
4. Open **Command Prompt** or **PowerShell**.
5. Change into the folder where you saved the file.

Example:

```powershell
cd $HOME\Downloads
```

6. Run the game:

```powershell
.\mazer.exe
```

If Windows shows a warning because the file came from the internet, you may
need to confirm that you want to run it.

## Installing on macOS

1. Download `mazer-macos-amd64`.
2. Open the **Terminal** app.
3. Change into the folder where the file was downloaded.

Example:

```bash
cd ~/Downloads
```

4. Make the file executable:

```bash
chmod +x mazer-macos-amd64
```

5. Run the game:

```bash
./mazer-macos-amd64
```

If macOS blocks the file because it was downloaded from the internet, you may
need to allow it in **System Settings > Privacy & Security**.

## Installing on Linux

1. Download `mazer-linux-amd64`.
2. Open your terminal.
3. Change into the folder where the file was downloaded.

Example:

```bash
cd ~/Downloads
```

4. Make the file executable:

```bash
chmod +x mazer-linux-amd64
```

5. Run the game:

```bash
./mazer-linux-amd64
```

## Building from Source

You only need this section if you want to build the game yourself.

1. Install Rust from [rustup.rs](https://rustup.rs).
2. Clone the repository:

```bash
git clone git@github.com:jwkunz/mazer.git
cd mazer
```

3. Run the game:

```bash
cargo run
```

4. Build an optimized release version:

```bash
cargo build --release
```

The release binary will be created in:

- `target/release/mazer` on Linux and macOS
- `target/release/mazer.exe` on Windows

## How to Play

When the game starts, you will see:

- A maze drawn with box characters
- `@` for your player position
- `X` for the exit
- A timer at the top of the screen

Your goal is to move `@` to `X`.

## Controls

- Up arrow: move up
- Down arrow: move down
- Left arrow: move left
- Right arrow: move right
- `q`: quit the game
- `Esc`: quit the game
- `Enter`: confirm a menu choice after you win

After winning, use the arrow keys to choose:

- `New Game`
- `Exit`

## Tips

- The maze is randomly generated each time.
- If your terminal window is too small, the game will tell you instead of
  drawing a broken screen.
- The timer updates while you play, but the maze itself only redraws when game
  state changes.

## Troubleshooting

### The program will not start

Make sure you are running the correct file for your operating system.

### Permission denied on macOS or Linux

Run:

```bash
chmod +x <filename>
```

Then try running the file again.

### The screen looks wrong

Try these steps:

1. Make your terminal window larger.
2. Use a modern terminal app.
3. Make sure your terminal font supports box-drawing characters.

### The game exits and my terminal looks odd afterward

This should not normally happen, but if it does, close and reopen your terminal.

## License

This project is licensed under the MIT License. See [LICENSE](LICENSE).
