use crate::schule::*;
use getopts::Options;
use std::time::Instant;
use std::{env, io, process};
mod schule;

fn main() {
    let mut input_lul_count;
    let args: Vec<String> = env::args().collect();
    let mut opts = Options::new();
    opts.optopt("l", "lul", "Anzahl der Lehrkräfte", "Lehrkräfte");

    let cmd_args = match opts.parse(&args[1..]) {
        Ok(m) => m,
        Err(f) => {
            println!("Error: {f}");
            process::exit(1);
        }
    };

    if !cmd_args.opt_present("l") {
        loop {
            println!("Bitte geben Sie die Anzahl an Lehrkräften ein:");
            let mut guess = String::new();
            io::stdin()
                .read_line(&mut guess)
                .expect("Fehler beim Lesen der Eingabe");
            match guess.trim().parse() {
                Ok(num) => {
                    input_lul_count = num;
                    break;
                }
                Err(_) => continue,
            };
        }
    } else {
        input_lul_count = cmd_args.opt_str("l").unwrap().parse().unwrap();
    }
    if input_lul_count<40{
        println!("Weniger als 40 lehrkräfte angegeben, setze die Anzahl auf 40");
        input_lul_count=40;
    }

    let nachnamen: Vec<&str> = include_str!("../data/nachnamen.txt").split('\n').collect();
    let vornamen: Vec<&str> = include_str!("../data/vornamen.txt").split('\n').collect();

    let mut schule = Schule::new(input_lul_count);
    let startzeit = Instant::now();
    println!("========================================\nStarte Generierung der Daten");
    schule.generiere_klassen();

    println!("Schüler:innen werden generiert...");
    let sustime = Instant::now();
    schule.generiere_sus(&nachnamen, &vornamen);
    let mut suscount = 0;
    for klassen in &schule.klassen {
        suscount += klassen.max_sus;
    }

    println!(
        "{} Schüler:innen in {}ms generiert",
        suscount,
        Instant::now().duration_since(sustime).as_millis()
    );

    println!("Lehrer:innen werden generiert...");
    let lultime = Instant::now();
    let mut fachschaften: Vec<Fachschaft> = Vec::new();
    for schulfach in FAECHER {
        fachschaften.push(Fachschaft {
            fach: String::from(schulfach),
            lehrkraefte: Vec::new(),
        })
    }
    schule.fachschaften = fachschaften;
    schule.generiere_lul(&nachnamen, &vornamen);
    println!(
        "{} Lehrer:innen in {}ms generiert",
        schule.anzahl_lul,
        Instant::now().duration_since(lultime).as_millis()
    );

    //Headerformat: Vorname|Nachname|Fach|Fachlehrer|Kursart|Kurs
    println!("Kurse werden generiert...");
    let kurstime = Instant::now();
    schule.generiere_kurse();
    println!(
        "{} Kurse in {}ms generiert",
        schule.kurse.len(),
        Instant::now().duration_since(kurstime).as_millis()
    );
    let filetime = Instant::now();
    schule.exportiere();
    println!(
        "Dateien in {}ms geschrieben",
        filetime.duration_since(startzeit).as_millis()
    );
    println!("Generierung beendet\n========================================\nBitte Enter zum Beenden drücken...");
    io::stdin().read_line(&mut String::new()).unwrap();
}
