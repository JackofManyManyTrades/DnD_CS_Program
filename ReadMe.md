DnD CS Program
A Rust program designed to automatically generate a character sheet from a wide variety of options or to format user input into a character sheet and print the sheet as a text file, a doc file, or into an output window.  Written in Rust to demonstrate proficiency with Rust programming.
📖 Table of Contents
Installation
Features
Project Structure
Configuration
Usage
Dependencies

Installation: 
Clone the repository:
PowerShell: 
	git clone <your-repository-url>
	cd DnD_CS_Program
Build the project:
To build the executable in debug mode:
PowerShell
	cargo build
To build a performance-optimized version:
PowerShell
	cargo build --release

Features:
Utilizes json files to allow access to large amounts of information without overloading memory.
Safety First: Built with Rust's strict type system to ensure data integrity during ingestion.
Other features still in progress...

📂 Project Structure
The project is structured to separate configuration from implementation:
Plaintext
DnD_CS_Program/
├── src/
│   └── DnD_CS_Program.rs  		# Main application logic
├── target/                      # Compiled artifacts (auto-generated)
├── Cargo.toml                   # Project manifest & metadata
├── Cargo.lock                   # Deterministic dependency locking
└── species_db.json            # Species data for processing
Structure still in progress...

Configuration: 
This project uses a custom [[bin]] section in the Cargo.toml to define the executable path. This allows the source file to live in src/account_test_program.rs while maintaining a clean output name.
Ini, TOML
[[bin]]
name = "DnD_CS_Program"
path = "src/DnD_CS_Program.rs"
🛠 Usage
To run the program directly via Cargo:
PowerShell
cargo run
Alternatively, you can run the compiled binary directly from the target folder:
PowerShell
./target/debug/DnD_CS_Program.exe
Note: If desired, you can update the json documents with additional classes and species, but be sure they are still named as specified within the source code.

Dependencies: 
Crate
Version
Purpose
In progress...