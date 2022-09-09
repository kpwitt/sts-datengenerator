use rand::Rng;
use std::fs;

#[derive(Debug)]
struct Kurs {
    lehrkraft: String,
    klasse: String,
    fach: String,
    kursnummer: u32,
}

fn main() {
    let anzahl_sus = 1600;
    let anzahl_lul = 160;
    let nachnamen = [
        "Müller",
        "Schmidt",
        "Schneider",
        "Fischer",
        "Weber",
        "Meyer",
        "Wagner",
        "Becker",
        "Schulz",
        "Hoffmann",
        "Schäfer",
        "Koch",
        "Bauer",
        "Richter",
        "Klein",
        "Wolf",
        "Schröder",
        "Neumann",
        "Schwarz",
        "Zimmermann",
        "Braun",
        "Krüger",
        "Hofmann",
        "Hartmann",
        "Lange",
        "Schmitt",
        "Werner",
        "Schmitz",
        "Krause",
        "Meier",
        "Lehmann",
        "Schmid",
        "Schulze",
        "Maier",
        "Köhler",
        "Herrmann",
        "König",
        "Walter",
        "Mayer",
        "Huber",
        "Kaiser",
        "Fuchs",
        "Peters",
        "Lang",
        "Scholz",
        "Möller",
        "Weiß",
        "Jung",
        "Hahn",
        "Schubert",
        "Vogel",
        "Friedrich",
        "Keller",
        "Günther",
        "Frank",
        "Berger",
        "Winkler",
        "Roth",
        "Beck",
        "Lorenz",
        "Baumann",
        "Franke",
        "Albrecht",
        "Schuster",
        "Simon",
        "Ludwig",
        "Böhm",
        "Winter",
        "Kraus",
        "Martin",
        "Schumacher",
        "Krämer",
        "Vogt",
        "Stein",
        "Jäger",
        "Otto",
        "Sommer",
        "Groß",
        "Seidel",
        "Heinrich",
        "Brandt",
        "Haas",
        "Schreiber",
        "Graf",
        "Schulte",
        "Dietrich",
        "Ziegler",
        "Kuhn",
        "Kühn",
        "Pohl",
        "Engel",
        "Horn",
        "Busch",
        "Bergmann",
        "Thomas",
        "Voigt",
        "Sauer",
        "Arnold",
        "Wolff",
        "Pfeiffer",
    ];
    let vornamen = [
        "Adam",
        "Amelie",
        "Anna",
        "Anton",
        "Ben",
        "Charlotte",
        "Clara",
        "David",
        "Elias",
        "Ella",
        "Emil",
        "Emilia",
        "Emily",
        "Emma",
        "Felix",
        "Finn",
        "Hanna",
        "Hannah",
        "Henry",
        "Ida",
        "Jakob",
        "Johanna",
        "Jonas",
        "Jonathan",
        "Lara",
        "Lea",
        "Lena",
        "Leni",
        "Leo",
        "Leon",
        "Leonie",
        "Levi",
        "Lia",
        "Liam",
        "Lina",
        "Lio",
        "Lotta",
        "Louis",
        "Luca",
        "Luisa",
        "Lukas",
        "Marie",
        "Mathilda",
        "Matteo",
        "Max",
        "Maximilian",
        "Mia",
        "Mila",
        "Milan",
        "Mira",
        "Moritz",
        "Nele",
        "Noah",
        "Nora",
        "Oskar",
        "Paul",
        "Samuel",
        "Sophia",
        "Sophie",
        "Theo",
    ];
    let faecher = [
        "BI", "CH", "D", "E", "EK", "F7", "GE", "IF", "I0", "KL", "KU", "L7", "M", "MU", "PH",
        "PK", "PS", "SN", "SP",
    ];
    let stufen = ["5", "6", "7", "8", "9", "EF", "Q1", "Q2"];
    let klassen = ["a", "b", "c", "d", "e", "f"];
    let mut rand = rand::thread_rng();

    //Headerformat: Vorname;Nachname;Interne ID-Nummer;E-Mail;Klasse
    let mut schueler = String::from("Vorname;Nachname;Interne ID-Nummer;E-Mail;Klasse\n");
    for _ in 1..anzahl_sus {
        let nachname = nachnamen[rand.gen_range(0..nachnamen.len())];
        let vorname = vornamen[rand.gen_range(0..vornamen.len())];
        let mail = format!(
            "{}.{}@meine.schule",
            vorname.to_lowercase(),
            nachname.to_lowercase()
        );
        let stufenindex = rand.gen_range(0..stufen.len());
        let stufe = stufen[stufenindex];
        let mut klasse = String::from(stufe);
        if stufenindex < 5 {
            klasse = format!("{}{}", &stufe, &klassen[rand.gen_range(0..6)]);
        }
        schueler.push_str(
            format!(
                "{};{};{};{};{}\n",
                vorname,
                nachname,
                rand.gen_range(125000..135000),
                mail.as_str(),
                klasse.as_str()
            )
            .as_str(),
        );
    }

    //Headerformat: firstname;lastname;idnumber;username;fakultas;email
    let mut lehrkraft = String::from("firstname;lastname;idnumber;username;fakultas;email\n");
    for x in 1..anzahl_lul {
        let nachname = nachnamen[rand.gen_range(0..nachnamen.len())];
        let vorname = vornamen[rand.gen_range(0..vornamen.len())];
        // println!("{}",vorname);
        let mail = format!(
            "{}.{}@meine.schule",
            vorname.to_lowercase(),
            nachname.to_lowercase()
        );
        let fach1 = faecher[rand.gen_range(0..faecher.len())];
        let fach2 = faecher[rand.gen_range(0..faecher.len())];
        let fakultas = format!("{},{}", fach1, fach2);
        let kv = &vorname[..vorname
            .char_indices()
            .nth(if vorname.len() <= 3 {
                vorname.len() - 1
            } else {
                3
            })
            .unwrap()
            .0];
        let kn = &nachname[..nachname
            .char_indices()
            .nth(if nachname.len() <= 3 {
                nachname.len() - 1
            } else {
                3
            })
            .unwrap()
            .0];
        lehrkraft.push_str(
            format!(
                "{};{};{};{};{};{}\n",
                vorname,
                nachname,
                x,
                format!("{}{}{}", &kv, &kn, rand.gen_range(0..34)),
                fakultas.as_str(),
                mail.as_str()
            )
            .as_str(),
        );
    }

    let mut kursliste: Vec<Kurs> = Vec::new();
    for stufe in ["5", "6", "7", "8", "9"] {
        for klasse in klassen {
            for _ in 0..8 {
                let fach = faecher[rand.gen_range(0..faecher.len())];
                let lehrer = get_random_lehrer(&fach, &lehrkraft.as_str());
                let k = Kurs {
                    lehrkraft: lehrer,
                    klasse: format!("{}{}", stufe, klasse),
                    fach: String::from(fach),
                    kursnummer: 0,
                };
                kursliste.push(k);
            }
        }
    }
    for stufe in ["EF", "Q1", "Q2"] {
        for fach in faecher {
            for x in 0..rand.gen_range(0..7) {
                let lehrer = get_random_lehrer(fach, &lehrkraft.as_str());
                let k = Kurs {
                    lehrkraft: lehrer,
                    fach: String::from(fach),
                    klasse: String::from(stufe),
                    kursnummer: x,
                };
                kursliste.push(k);
            }
        }
    }

    //Headerformat: Vorname|Nachname|Fach|Fachlehrer|Kursart|Kurs
    let mut kurse = String::from("Vorname|Nachname|Fach|Fachlehrer|Kursart|Kurs\n");
    for kurs in &kursliste {
        for sus in schueler.lines() {
            let mut sus_faecher: Vec<&str> = Vec::new();
            if !sus_faecher.contains(&kurs.fach.as_str()) {
                sus_faecher.push(&kurs.fach);
                let stmp: Vec<&str> = sus.split(';').collect();
                if kurs.klasse == stmp[4] {
                    // println!("SuS: {:?} | Kurs: {:?}", stmp, kurs);
                    let tmps: Vec<&str> = sus.split(';').collect();
                    if kurs.klasse.as_str().contains("EF")
                        || kurs.klasse.as_str().contains("Q1")
                        || kurs.klasse.as_str().contains("Q2")
                    {
                        kurse.push_str(
                            format!(
                                "{}|{}|{}|{}|GKM|{}\n",
                                tmps[0],
                                tmps[1],
                                kurs.fach,
                                kurs.lehrkraft,
                                format!("GK{}", kurs.kursnummer)
                            )
                            .as_str(),
                        );
                    } else {
                        kurse.push_str(
                            format!(
                                "{}|{}|{}|{}|PUK|{}\n",
                                tmps[0], tmps[1], kurs.fach, kurs.lehrkraft, kurs.klasse
                            )
                            .as_str(),
                        );
                    }
                }
            }
        }
    }

    match fs::write("./sus.csv", schueler) {
        Ok(_) => {}
        Err(_) => panic!("Fehler beim schreiben von lul.csv"),
    }
    match fs::write("./lul.csv", lehrkraft) {
        Ok(_) => {}
        Err(_) => panic!("Fehler beim schreiben von lul.csv"),
    }
    match fs::write("./kurse.csv", kurse) {
        Ok(_) => {}
        Err(_) => panic!("Fehler beim schreiben von kurse.csv"),
    }
}

fn get_random_lehrer(fach: &str, luls: &str) -> String {
    let mut fachlehrer: Vec<&str> = Vec::new();
    for line in luls.lines() {
        let lt: Vec<&str> = line.split(';').collect();
        if lt[4].contains(&fach) {
            fachlehrer.push(line);
        }
    }
    assert!(
        fachlehrer.len() > 0,
        "kein Lehrer für Fach {} gefunden",
        String::from(fach)
    );
    let random_lul: Vec<&str> = fachlehrer[rand::thread_rng().gen_range(0..fachlehrer.len())]
        .split(';')
        .collect();
    return String::from(random_lul[3]);
}
