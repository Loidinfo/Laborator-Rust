use rusqlite::Connection;
use std::{fs, io};
trait MyTrait {
    fn get_name(&self) -> &str;
    fn exec(&mut self, args: &[&str]);
}

struct PingCommand {}

impl MyTrait for PingCommand {
    fn get_name(&self) -> &str {
        "ping"
    }

    fn exec(&mut self, _args: &[&str]) {
        println!("pong!");
    }
}

struct CountCommand {}

impl MyTrait for CountCommand {
    fn get_name(&self) -> &str {
        "count"
    }

    fn exec(&mut self, args: &[&str]) {
        println!("counted {} args", args.len());
    }
}

struct TimesCommand {
    count: u32,
}

impl MyTrait for TimesCommand {
    fn get_name(&self) -> &str {
        "times"
    }

    fn exec(&mut self, _args: &[&str]) {
        match self.count.checked_add(1) {
            Some(n) => {
                self.count = n;
                println!("{}", self.count);
            }
            None => println!("Eroare"),
        }
    }
}

struct EchoCommand {}

impl MyTrait for EchoCommand {
    fn get_name(&self) -> &str {
        "echo"
    }

    fn exec(&mut self, args: &[&str]) {
        println!("{}", args.join(" "));
    }
}

struct Terminal {
    comenzi: Vec<Box<dyn MyTrait>>,
}

impl Terminal {
    fn new() -> Self {
        Self {
            comenzi: Vec::new(),
        }
    }

    fn register(&mut self, comanda: Box<dyn MyTrait>) {
        self.comenzi.push(comanda);
    }

    fn sugereaza(&self, nume: &str) -> Option<&str> {
        if nume.eq_ignore_ascii_case("stop") {
            return Some("stop");
        }

        for comanda in &self.comenzi {
            if nume.eq_ignore_ascii_case(comanda.get_name()) {
                return Some(comanda.get_name());
            }
        }

        None
    }

    fn run(&mut self) -> io::Result<()> {
        let continut = fs::read_to_string("p1.txt")?;

        for (nr, linie) in continut.lines().enumerate() {
            let mut cuvinte = linie.split_whitespace();

            let nume = match cuvinte.next() {
                Some(nume) => nume,
                None => {
                    println!("Linia {} este goala.", nr + 1);
                    continue;
                }
            };

            let args: Vec<&str> = cuvinte.collect();

            if nume == "stop" {
                println!("Terminal oprit!");
                break;
            }

            let mut gasit = false;

            for comanda in &mut self.comenzi {
                if comanda.get_name() == nume {
                    comanda.exec(&args);
                    gasit = true;
                    break;
                }
            }

            if !gasit {
                match self.sugereaza(nume) {
                    Some(sugestie) => {
                        println!(
                            "Comanda '{}' nu exista. Ai vrut sa scrii '{}'?",
                            nume, sugestie
                        );
                    }
                    None => {
                        println!("Eroare: comanda '{}' nu exista.", nume);
                    }
                }
            }
        }

        Ok(())
    }
}
//p2
struct BookmarkCommand {
    conn: Connection,
}

impl BookmarkCommand {
    
    fn new() -> rusqlite::Result<Self> {
        let conn = Connection::open("bookmarks.db")?;

        conn.execute(
            "CREATE TABLE IF NOT EXISTS bookmarks (
                name TEXT NOT NULL,
                url TEXT NOT NULL
            )",
            (),
        )?;

        Ok(Self { conn })
    }

    
    fn add(&self, name: &str, url: &str) -> rusqlite::Result<()> {
        self.conn.execute(
            "INSERT INTO bookmarks (name, url) VALUES (?1, ?2)",
            (name, url),
        )?;

        println!("Bookmark '{}' adaugat!", name);
        Ok(())
    }

    fn search(&self, name: &str) -> rusqlite::Result<()> {
        let mut stmt = self.conn.prepare(
            "SELECT name, url FROM bookmarks
             WHERE name LIKE ?1
             ORDER BY name",
        )?;

        let pattern = format!("%{}%", name);

        let rezultate = stmt.query_map([pattern], |row| {
            let name: String = row.get(0)?;
            let url: String = row.get(1)?;

            Ok((name, url))
        })?;

        let mut gasit = false;

        for rezultat in rezultate {
            let (name, url) = rezultat?;
            println!("{} -> {}", name, url);
            gasit = true;
        }

        if !gasit {
            println!("Nu exista bookmarkuri pentru '{}'.", name);
        }

        Ok(())
    }
}


impl MyTrait for BookmarkCommand {
    fn get_name(&self) -> &str {
        "bk"
    }

    fn exec(&mut self, args: &[&str]) {
        let rezultat = match args {
            ["add", name, url] => self.add(name, url),
            ["search", name] => self.search(name),
            _ => {
                println!("Utilizare:");
                println!("bk add <name> <url>");
                println!("bk search <name>");
                return;
            }
        };

        if let Err(error) = rezultat {
            println!("Eroare SQLite: {}", error);
        }
    }
}
fn main() {
    let mut terminal = Terminal::new();

    terminal.register(Box::new(PingCommand {}));
    terminal.register(Box::new(CountCommand {}));
    terminal.register(Box::new(TimesCommand { count: 0 }));
    terminal.register(Box::new(EchoCommand {}));

    if let Err(error) = terminal.run() {
        println!("Eroare: {}", error);
    }

    match BookmarkCommand::new() {
        Ok(bk) => {
            terminal.register(Box::new(bk));
        }
        Err(error) => {
            println!("Eroare la deschiderea bazei de date: {}", error);
        }
    }

    if let Err(error) = terminal.run() {
        println!("Eroare: {}", error);
    }
}
