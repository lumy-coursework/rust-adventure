use std::io::{self, Write};

#[derive(Debug)]
struct Task {
    id: u32,
    title: String,
    done: bool,
}

struct TaskStore {
    tasks: Vec<Task>,
    next_id: u32,
}

impl TaskStore {
    fn new() -> Self {
        TaskStore {
            tasks: Vec::new(),
            next_id: 1,
        }
    }

    fn add(&mut self, title: String) {
        let task = Task {
            id: self.next_id,
            title,
            done: false,
        };
        self.next_id += 1;
        self.tasks.push(task);
        println!("Task ditambahkan.");
    }

    fn list(&self) {
        if self.tasks.is_empty() {
            println!("Belum ada task.");
            return;
        }
        for task in &self.tasks {
            let status = if task.done { "[x]" } else { "[ ]" };
            println!("{} {} - {}", status, task.id, task.title);
        }
    }

    fn done(&mut self, id: u32) {
        match self.tasks.iter_mut().find(|t| t.id == id) {
            Some(task) => {
                task.done = true;
                println!("Task {} ditandai selesai.", id);
            }
            None => println!("Task dengan id {} tidak ditemukan.", id),
        }
    }

    fn remove(&mut self, id: u32) {
        let len_before = self.tasks.len();
        self.tasks.retain(|t| t.id != id);
        if self.tasks.len() < len_before {
            println!("Task {} dihapus.", id);
        } else {
            println!("Task dengan id {} tidak ditemukan.", id);
        }
    }
}

fn print_help() {
    println!("Perintah yang tersedia:");
    println!("  add <judul task>");
    println!("  list");
    println!("  done <id>");
    println!("  remove <id>");
    println!("  help");
    println!("  quit");
}

fn main() {
    let mut store = TaskStore::new();
    print_help();

    loop {
        print!("> ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Gagal membaca input");

        let input = input.trim();
        if input.is_empty() {
            continue;
        }

        let mut parts = input.splitn(2, ' ');
        let command = parts.next().unwrap_or("");
        let argument = parts.next().unwrap_or("").trim();

        match command {
            "add" => {
                if argument.is_empty() {
                    println!("Judul task tidak boleh kosong. Contoh: add Beli kopi");
                } else {
                    store.add(argument.to_string());
                }
            }
            "list" => store.list(),
            "done" => match argument.parse::<u32>() {
                Ok(id) => store.done(id),
                Err(_) => println!("ID harus berupa angka. Contoh: done 1"),
            },
            "remove" => match argument.parse::<u32>() {
                Ok(id) => store.remove(id),
                Err(_) => println!("ID harus berupa angka. Contoh: remove 1"),
            },
            "help" => print_help(),
            "quit" | "exit" => {
                println!("Sampai jumpa!");
                break;
            }
            _ => println!("Perintah tidak dikenal. Ketik 'help' untuk bantuan."),
        }
    }
}