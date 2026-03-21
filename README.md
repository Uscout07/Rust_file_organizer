# 🗂️ Smart File Organizer (Rust)

A simple CLI tool built in Rust that scans a directory and organizes files based on their extensions.

---

## 🚀 Features

* 📂 Reads files from a directory
* 🧠 Detects file extensions safely
* ⚠️ Handles errors gracefully (no crashes)
* 🔍 Supports files with:

  * No extension
  * Invalid/unsupported extensions
* 🧱 Built using idiomatic Rust concepts:

  * `Result` & error handling
  * `Option` handling
  * Pattern matching
  * Closures (`and_then`)

---

## 🧠 How It Works

The program follows this flow:

```
Read directory
   ↓
Iterate over files
   ↓
Extract file extension
   ↓
Convert to valid string
   ↓
Print result
```

---

## 🛠️ Tech Stack

* Rust 🦀
* Standard Library (`std::fs`, `std::path`)

---

## 📦 Project Structure

```
src/
 └── main.rs
```

(Currently single-file, will be modularized later)

---

## ⚙️ Setup & Run

### 1. Clone the repository

```bash
git clone https://github.com/your-username/smart-file-organizer.git
cd smart-file-organizer
```

### 2. Run the project

```bash
cargo run -- "path" 
```
Dry run

```bash
cargo run -- "path" --dry-run
```
---

## 🧪 Example Output

```
file.jpg → jpg
document.pdf → pdf
README → no extension
```

---

## 📚 Key Learnings

This project focuses on mastering core Rust concepts:

* Understanding `Result<T, E>` vs `Option<T>`
* Safe handling of filesystem operations
* Converting `OsStr` → `&str`
* Using closures (`|x| ...`)
* Avoiding `unwrap()` in production code

---

## 🔮 Future Improvements

* 📁 Auto-organize files into folders (images, docs, videos)
* 🧵 Multi-threaded processing
* 🧾 Logging system
* 🧭 CLI arguments (`--path`, `--dry-run`)
* 🔁 Recursive directory scanning

---

## ⚠️ Note

This project is part of a learning journey into Rust and systems programming. The focus is on writing safe, idiomatic code rather than quick hacks.

---

## 🤝 Contributing

Feel free to fork and experiment. Suggestions and improvements are welcome.

---

## 📜 License

MIT License
