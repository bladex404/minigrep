---
__Features__

- search string over a file
- search string over folders

Uses Rust Multithreading with threadpool for searching different files.
---

**Crates Used**

- colored
- num_cpus
- threadpool
- walkdir

---

## Usuage

Rust Cargo must be installed.
Clone the repo.

```
git clone https://github.com/bladex404/minigrep.git
```

```
cd minigrep
```

For building and systemwide config

```
cargo build --release
mv /target/build/release/minigrep /usr/bin
```

Running the program

```
minigrep -[f for folder | anything for file] <searchstring> <fileorfolder>
```
