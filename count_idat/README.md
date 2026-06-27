# count_idat — IDAT File Completeness Checker

`count_idat` is a Rust CLI tool that scans a directory containing Illumina IDAT files and verifies whether each chip contains the expected number of samples. It identifies missing sample positions, supports optional date filtering, and runs entirely through **interactive stdin prompts** — no command‑line arguments required.


## 🚀 Features

- Fully interactive (directory path, date filter, sample count)
- Recursively scans for `_Red.idat` and `_Grn.idat` files
- Extracts sample IDs and chip positions (e.g., `R01C01`)
- Detects missing sample positions per chip
- Optional date filtering (`YYMMDD` or `YYMMDD-YYMMDD`)
- Auto‑detects expected sample count for known array types:
  - EPICv2 → 8 samples  
  - H3Africa → 8 samples  
  - GSA+MDv3 → 24 samples  
  - Pulses → 24 samples
- Works on Linux and Windows


## 📥 Installation

Install Rust (includes `cargo` and `rustc`):

https://doc.rust-lang.org/cargo/getting-started/installation.html

Clone the repository:

```bash
git clone <repo-url>
cd count_idat
```


## 📥 How it works
- When you run the program, it prompts you for:
    1. Directory path
    2. Date filter
        - YYMMDD
        - YYMMDD-YYMMDD
        - or press Enter for no filter
    3. Expected samples per chip
        - Auto‑detected for known arrays
        - Or enter your own number

- The tool then:
    - Recursively scans the directory
    - Identifies IDAT files and extracts:
        - Sample ID
        - Position token (RxxCyy)
    - Tracks which positions are present or missing
    - Applies date filtering if provided
    - Prints:
        - Missing sample positions per chip
        - Total IDAT files counted
        - Warnings for directories with no matching files


## Running the Program (Interactive Mode)
- Run in terminal:
```bash
cargo run
```

- Example of the prompts for input:
```bash
Enter directory path: /data/idats
Enter date filter (YYMMDD or YYMMDD-YYMMDD), or press Enter for no filter: 260615-260616
Array EPICv2 detected. Number of samples expected is 8.
Press Enter to continue or enter another expected number of samples:
Using default: 8 samples per chip
```

## Building
- Debug build
```bash
cargo build
```

- Release build
```bash
cargo build --release
./target/release/count_idat
```

### Windows Notes
- Build normally:
```bash
cargo build
```

- If you see the below error;
```bash
error: linking with link.exe failed
```
*Install the GNU toolchain*
```bash
rustup toolchain install stable-x86_64-pc-windows-gnu
rustup default stable-x86_64-pc-windows-gnu
cargo build
```

### dlltool.exe missing?
- Install MSYS2 and MinGW‑w64:
      1. Install MSYS2 from https://www.msys2.org
      2. Open MSYS2 UCRT64 terminal
      3. Install toolchain:
      ```bash
      pacman -S --needed base-devel mingw-w64-ucrt-x86_64-toolchain mingw-w64-ucrt-x86_64-binutils
      # Or if cross-building from Liux machine
      sudo apt-get install mingw-w64
      ```
      4. Add (C:\msys64\ucrt64\bin) to PATH:
      5. Verify
      ```bash
      dlltool --version
      ```

### Cross‑Compilation
- General Rust cross‑compilation guide in this [blog](https://medium.com/rust-rock/effortless-cross-compilation-for-rust-building-for-any-platform-6cce81558123)



## Testing
- Run tests:
```bash
# Run all tests
cargo test -- --nocapture
# Run integration tests
cargo test --test integration -- --nocapture
```
- Use `--nocapture` to see the program's stdout from integration tests (helpful while debugging). The integration tests create temporary directories and files and provide stdin automatically, so they won't block.

## Assumptions
- The tool assumes:
    - Each sample has both _Red.idat and _Grn.idat
    - A barcode contains only samples belonging to that barcode
    - Sample positions follow Illumina layout:
        - R01C01, R01C02, …, R01C12, R02C01, …
    - The number of IDAT files is equal to or less than expected
      (extra files are not flagged)
    - Missing samples always lack both Red and Green files


### Files of Interest
- Cargo.toml — crate metadata
- src/main.rs — main program logic
- src/utils.rs — shared input helpers
- tests/ — integration tests
