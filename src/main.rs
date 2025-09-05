use colored::Colorize;
use minigrep::search;
use std::error::Error;
use std::fs;
use std::sync::Arc;
use std::{env, process};
use threadpool::ThreadPool;
use walkdir::WalkDir;
#[derive(Debug, Default, Clone)]
struct Configs {
    flag: String,
    query: String,
    fileorfolder: String,
}
impl Configs {
    fn build(args: &[String]) -> Result<Self, Box<dyn Error>> {
        if args.len() != 4 {
            return Err("Usuage: minigrep <searchstring> <fileorfolder>".into());
        }
        let flag = args[1].clone();
        let query = args[2].clone();
        let fileorfolder = args[3].clone();
        Ok(Configs {
            flag,
            query,
            fileorfolder,
        })
    }
}
fn run(config: Configs) -> Result<(), Box<dyn Error>> {
    let contents = match fs::read_to_string(&config.fileorfolder) {
        Ok(content) => content,
        //skipping nonutf files
        Err(e) if e.kind() == std::io::ErrorKind::InvalidData => {
            return Ok(());
        }
        Err(_) => process::exit(0),
    };

    let map = search(config.query.as_str(), contents.as_str());

    for (k, v) in map {
        println!("{} : {}", k.to_string().green(), v.blue());
    }

    Ok(())
}
fn main() {
    let args: Vec<String> = env::args().collect();
    let mut config: Configs = Configs::default();
    match Configs::build(&args) {
        Ok(c) => {
            config.query = c.query;
            config.fileorfolder = c.fileorfolder;
            config.flag = c.flag
        }
        Err(err) => {
            eprintln!("{}", err);
            process::exit(1);
        }
    }
    if config.flag == "-f".to_string() {
        let mut files: Vec<String> = Vec::new();
        for entry in WalkDir::new(&config.fileorfolder) {
            if let Ok(entry) = entry {
                if entry.file_type().is_file() {
                    files.push(entry.path().display().to_string());
                }
            }
        }
        let num_threads = num_cpus::get();
        let pool = ThreadPool::new(num_threads);
        let afiles = Arc::new(files);
        for file in afiles.iter() {
            let file = file.clone();
            let aconfig = config.clone();
            pool.execute(move || {
                let iconfig = Configs {
                    fileorfolder: file.to_string(),
                    ..aconfig
                };
                if let Err(e) = run(iconfig) {
                    eprintln!("Application error: {}", e);
                }
            });
        }
        pool.join();
    } else {
        if let Err(e) = run(config) {
            eprintln!("Application error: {}", e);
            process::exit(1);
        }
    }
}
