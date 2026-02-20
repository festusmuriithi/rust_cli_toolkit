# Getting Started with Rust: Building an Interactive CLI Application

## 1. Objective

This project explores Rust as a modern systems programming language by building a simple interactive command-line application.

The goal was to:

- Install Rust on Windows
- Understand Cargo (Rust’s build tool and package manager)
- Create a new Rust project
- Build and run a minimal working CLI example
- Handle user input using standard input
- Document errors encountered and how they were resolved

The final output is a personalized interactive CLI application written in Rust.
## 2. Overview of Rust

Rust is a modern systems programming language focused on performance, memory safety, and reliability. It prevents common programming errors such as null pointer dereferencing and data races at compile time.

### Where Rust is Used

- Backend services
- WebAssembly applications
- Embedded systems
- CLI tools
- High-performance systems software

Rust was originally sponsored by Mozilla and is widely adopted in production systems due to its safety guarantees and speed.
## 3. System Requirements

Operating System:
- Windows 10 or later

Required Tools:
- Rust (installed via rustup)
- Cargo (comes with Rust)
- Visual Studio Build Tools (Desktop development with C++)
- Visual Studio Code

Verification Commands:

```bash
rustc --version
cargo --version
## 4. Installation & Setup

### Step 1: Install Rust

Rust was installed using the official installer from:

https://www.rust-lang.org/tools/install

After downloading and running the installer, the default installation option was selected.

### Step 2: Verify Installation

After restarting the system, the following commands were used to verify installation:

```bash
rustc --version
cargo --version
## 6. AI Prompt Journal

Generative AI was used throughout the learning process to understand Rust concepts and troubleshoot issues.

### Prompt 1
"Explain what Cargo does in Rust and why it is important for beginners."

**Summary of Response:**
The AI explained that Cargo is Rust’s build system and package manager. It helps manage dependencies, compile projects, and run applications.

**Reflection:**
This clarified how Rust projects are structured and why Cargo simplifies project setup compared to manually compiling files.

---

### Prompt 2
"Why am I getting 'link.exe not found' when compiling a Rust project on Windows?"

**Summary of Response:**
The AI explained that Rust (MSVC version) depends on Microsoft C++ build tools and requires the Visual Studio linker.

**Resolution:**
The issue was resolved by installing "Build Tools for Visual Studio" and selecting "Desktop development with C++".

**Reflection:**
This was particularly helpful because the error message was unclear at first. The AI provided clear guidance on identifying and fixing the issue.

---

### Prompt 3
"Show me how to read user input in Rust using std::io."

**Summary of Response:**
The AI provided a basic example using `io::stdin().read_line()` and explained mutable variables and string trimming.

**Reflection:**
This helped transform the basic Hello World program into an interactive CLI application.
## 7. Common Issues & Fixes

### Issue 1: rustc not recognized

Error:
'rustc' is not recognized as an internal or external command.

Cause:
The system PATH was not refreshed after installation.

Solution:
Restarting the system resolved the issue.

---

### Issue 2: linker `link.exe` not found

Error:
error: linker `link.exe` not found

Cause:
Rust on Windows (MSVC target) requires Microsoft C++ Build Tools.

Solution:
Installed "Build Tools for Visual Studio" and selected the "Desktop development with C++" workload.

After installation and restart, the project compiled successfully.
## 8. References

- Official Rust Documentation: https://doc.rust-lang.org
- Rust Installation Guide: https://www.rust-lang.org/tools/install
- Cargo Documentation: https://doc.rust-lang.org/cargo/
- Microsoft Visual Studio Build Tools: https://visualstudio.microsoft.com/downloads/
