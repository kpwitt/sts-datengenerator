use rand::prelude::ThreadRng;
use rand::{Rng, RngCore};
use std::fs;
use substring::Substring;
use uuid::Uuid;

const HAUPTFAECHER: [&str; 3] = ["D", "E", "M"];
const NEBENFAECHER: [&str; 15] = [
    "BI", "CH", "EK", "F7", "GE", "IF", "I0", "KU", "L7", "MU", "PH", "PK", "PS", "SN", "SP",
];
pub(crate) const FAECHER: [&str; 18] = [
    "D", "E", "M", "BI", "CH", "EK", "F7", "GE", "IF", "I0", "KU", "L7", "MU", "PH", "PK", "PS",
    "SN", "SP",
];

#[derive(Debug)]
pub(crate) struct Kurs {
    lehrkraft: String,
    fach: String,
    kursnummer: u32,
    sus: Vec<SuS>,
    art: String,
    abschnitt: u8,
}

#[derive(Debug, Clone)]
pub(crate) struct Fachschaft {
    pub(crate) fach: String,
    pub(crate) lehrkraefte: Vec<String>,
}

#[derive(Debug, Clone)]
struct SuS {
    vorname: String,
    nachname: String,
    id: u32,
    username: String,
    mail: String,
    elternmail: String,
    seriennumer: String,
}

#[derive(Debug)]
pub(crate) struct LuL {
    vorname: String,
    nachname: String,
    id: u32,
    kuerzel: String,
    mail: String,
    fakultas: String,
    seriennummer: String,
}

#[derive(Debug, Clone)]
pub(crate) struct Klasse {
    bezeichnung: String,
    pub(crate) max_sus: u32,
    sus: Vec<SuS>,
}

#[derive(Debug)]
pub(crate) struct Schule {
    pub(crate) anzahl_lul: u32,
    pub(crate) kurse: Vec<Kurs>,
    lul: Vec<LuL>,
    sus_ref_vec: Vec<SuS>,
    pub(crate) fachschaften: Vec<Fachschaft>,
    pub(crate) klassen: Vec<Klasse>,
    suscount: u32,
    rand: ThreadRng,
}

impl Schule {
    pub(crate) fn new(max_lul: u32) -> Self {
        Self {
            anzahl_lul: max_lul,
            kurse: Vec::new(),
            lul: Vec::new(),
            sus_ref_vec: Vec::new(),
            fachschaften: Vec::new(),
            klassen: Vec::new(),
            suscount: 0,
            rand: rand::rng(),
        }
    }

    pub(crate) fn exportiere(&mut self) {
        //Header-Strings
        let mut schueler = String::from(
            "Vorname;Nachname;Interne ID-Nummer;E-Mail (privat);Erzieher 1: E-Mail;Klasse\n",
        );
        let mut aixsus = String::from("Referenz-Id;Anmeldename;E-Mail\n");
        let mut lehrkraft = String::from("firstname;lastname;idnumber;username;fakultas;email;serialnumber\n");
        let mut kurse = Vec::new();
        kurse.push(String::from("Vorname|Nachname|Fach|Fachlehrer|Kursart|Kurs|Abschnitt"));
        let mut eltern =
            String::from("Schüler-Klasse;Schüler-Nachname;Schüler-Vorname;2. Person: E-Mail\n");
        let mut zweitaccounts = String::from("Interne ID-Nummer\n");
        let mut temp_accounts = String::from("");
        let mut jamf_sus_sn = String::from("Vorname;Nachname;Klasse;Seriennummer\n");
        let mut jamf_accounts = String::from("Vorname;Nachname;Klasse;JAMF (ja/nein/fehlt)\n");

        for klasse in &self.klassen {
            for sus in &klasse.sus {
                schueler.push_str(
                    format!(
                        "{};{};{};{};{};{}\n",
                        sus.vorname,
                        sus.nachname,
                        sus.id,
                        sus.mail,
                        sus.elternmail,
                        klasse.bezeichnung
                    )
                    .as_str(),
                );
                aixsus.push_str(format!("{};{};{}\n", sus.id, sus.username, sus.mail).as_str());
                if !sus.elternmail.is_empty() {
                    eltern.push_str(
                        format!(
                            "{};{};{};{}\n",
                            klasse.bezeichnung, sus.nachname, sus.vorname, sus.elternmail
                        )
                        .as_str(),
                    );
                    if self.rand.random_range(0..100) < 4 {
                        zweitaccounts.push_str(format!("{}\n", sus.id).as_str());
                    }
                }
                if (self.rand.next_u32() as f64) < (u32::MAX as f64 * 0.01) {
                    temp_accounts.push_str(format!("{}\n", sus.id).as_str());
                }
                jamf_sus_sn.push_str(
                    format!(
                        "{};{};{};{}\n",
                        sus.vorname, sus.nachname, klasse.bezeichnung, sus.seriennumer
                    )
                    .as_str(),
                );
                jamf_accounts.push_str(
                    format!(
                        "{};{};{};{}\n",
                        sus.vorname.as_str(),
                        sus.nachname.as_str(),
                        klasse.bezeichnung.as_str(),
                        match ["5", "6", "7", "8"].contains(
                            &Self::extrahiere_stufe_aus_klasse(klasse.bezeichnung.as_str())
                                .as_str()
                        ) {
                            true => "nein",
                            false => "ja",
                        }
                    )
                    .as_str(),
                );
            }
        }

        for lul in &self.lul {
            lehrkraft.push_str(
                format!(
                    "{};{};{};{};{};{};{}\n",
                    lul.vorname,
                    lul.nachname,
                    lul.id,
                    lul.kuerzel,
                    lul.fakultas,
                    lul.mail,
                    lul.seriennummer
                )
                .as_str(),
            )
        }

        for kurs in &self.kurse {
            for sus in &kurs.sus {
                kurse.push(
                    format!(
                        "{}|{}#{}|{}|{}|{}|{}|{}",
                        sus.vorname,
                        sus.nachname,
                        self.get_sus_aus_klasse(&self.klassen, &sus.id),
                        kurs.fach,
                        kurs.lehrkraft,
                        kurs.art,
                        if kurs.art == "PUT" {
                            format!("{}-{}", kurs.fach, kurs.kursnummer)
                        } else {
                            String::from("")
                        },
                        kurs.abschnitt
                    ),
                );
            }
        }

        match fs::write("./sus.csv", schueler) {
            Ok(_) => {}
            Err(_) => panic!("Fehler beim Schreiben der Datei lul.csv"),
        }
        match fs::write("./lul.csv", lehrkraft) {
            Ok(_) => {}
            Err(_) => panic!("Fehler beim Schreiben der Datei lul.csv"),
        }
        kurse[1..].sort();
        match fs::write("./kurse.csv", kurse.join("\n").as_str()) {
            Ok(_) => {}
            Err(_) => panic!("Fehler beim Schreiben der Datei kurse.csv"),
        }
        match fs::write("./AlleSchueler_aix.csv", aixsus) {
            Ok(_) => {}
            Err(_) => panic!("Fehler beim Schreiben der Datei AlleSchueler_aix.csv"),
        }
        match fs::write("./eltern.csv", eltern) {
            Ok(_) => {}
            Err(_) => panic!("Fehler beim Schreiben der Datei eltern.csv"),
        }
        match fs::write("./zweitaccounts.csv", zweitaccounts) {
            Ok(_) => {}
            Err(_) => panic!("Fehler beim Schreiben der Datei zweitaccounts.csv"),
        }
        match fs::write("./OhneDV.csv", temp_accounts) {
            Ok(_) => {}
            Err(_) => panic!("Fehler beim Schreiben der Datei OhneDV.csv"),
        }
        match fs::write("./iPad-Seriennummers.csv", jamf_sus_sn) {
            Ok(_) => {}
            Err(_) => panic!("Fehler beim Schreiben der Datei iPad-Seriennummers.csv"),
        }
        match fs::write("./JAMF-Zustimmung.csv", jamf_accounts) {
            Ok(_) => {}
            Err(_) => panic!("Fehler beim Schreiben der Datei iPad-Seriennummers.csv"),
        }
    }

    fn get_sus_aus_klasse(&self, klassen: &Vec<Klasse>, id: &u32) -> String {
        for klasse in klassen {
            for schueler in &klasse.sus {
                if &schueler.id == id {
                    return klasse.bezeichnung.clone();
                }
            }
        }
        "".to_owned()
    }

    pub(crate) fn generiere_kurse(&mut self) {
        let klassen = self.klassen.clone();
        for klasse in klassen {
            for fach in HAUPTFAECHER {
                let fachschaftsindex = get_fachschaft_by_fach(fach, &self.fachschaften) as usize;
                self.weise_kurse_zu(&klasse, fach, fachschaftsindex);
            }
            for fach in NEBENFAECHER {
                let rand = self.rand.random_range(0..100);
                if rand > 33 {
                    let fachschaftsindex =
                        get_fachschaft_by_fach(fach, &self.fachschaften) as usize;
                    self.weise_kurse_zu(&klasse, fach, fachschaftsindex);
                }
            }
        }
    }

    fn weise_kurse_zu(&mut self, klasse: &Klasse, fach: &str, fachschaftsindex: usize) {
        if !["EF", "Q1", "Q2"].contains(&klasse.bezeichnung.as_str()) {
            //Sek I
            self.kurse.push(Kurs {
                fach: String::from(fach),
                // klasse: String::from(&klasse.bezeichnung),
                lehrkraft: get_random_lehrer(
                    fach,
                    self.fachschaften.get(fachschaftsindex).unwrap(),
                ),
                // max_sus: klasse.max_sus,
                kursnummer: 0,
                sus: klasse.sus.clone(),
                art: String::from("PUK"),
                abschnitt: 1,
            });
        } else {
            let mut kurscount = 1;
            let mut stufen_sus = klasse.sus.clone();
            while !stufen_sus.is_empty() {
                let m_sus = self.rand.random_range(22..30);
                self.kurse.push(Kurs {
                    fach: String::from(fach),
                    lehrkraft: get_random_lehrer(
                        fach,
                        self.fachschaften.get(fachschaftsindex).unwrap(),
                    ),
                    kursnummer: kurscount,
                    sus: || -> Vec<SuS> {
                        let mut svec: Vec<SuS> = Vec::new();
                        for _ in 0..m_sus {
                            if stufen_sus.is_empty() {
                                return svec;
                            }
                            if stufen_sus.len() > m_sus {
                                let sindex = self.rand.random_range(0..(stufen_sus.len() - m_sus));
                                svec.push(stufen_sus.get(sindex).unwrap().clone());
                                stufen_sus.swap_remove(sindex);
                            } else if svec.is_empty() {
                                svec.append(&mut stufen_sus);
                            } else {
                                return svec;
                            }
                        }
                        svec
                    }(),
                    art: String::from("PUT"),
                    abschnitt: 1,
                });
                kurscount += 1;
                if (self.rand.random_range(0..100)) > 1 {
                    let last_kurs = self.kurse.last().unwrap();
                    self.kurse.push(Kurs {
                        lehrkraft: last_kurs.lehrkraft.clone(),
                        fach: last_kurs.fach.clone(),
                        kursnummer: last_kurs.kursnummer,
                        sus: last_kurs.sus.clone(),
                        art: last_kurs.art.clone(),
                        abschnitt: 2,
                    });
                    kurscount += 1;
                }
            }
        }
    }

    pub(crate) fn generiere_lul(&mut self, nachnamen: &[&str], vornamen: &[&str]) {
        let mut rand = rand::rng();
        for x in 1..self.anzahl_lul {
            let nachname = nachnamen
                .get(rand.random_range(0..nachnamen.len()))
                .expect("Ungültiger Index")
                .trim();
            let vorname = vornamen
                .get(rand.random_range(0..vornamen.len()))
                .expect("Ungültiger Index")
                .trim();
            let mail = format!(
                "{}.{}@lehrkraft.meine.schule",
                vorname.to_lowercase(),
                nachname.to_lowercase()
            );
            let fach1 = FAECHER[rand.random_range(0..FAECHER.len())];
            let mut fach2 = FAECHER[rand.random_range(0..FAECHER.len())];
            while fach1 == fach2 {
                fach2 = FAECHER[rand.random_range(0..FAECHER.len())];
            }
            let kv = vorname.substring(0, 3);
            let kn = nachname.substring(0, 3);
            let kuerzel = format!("{}{}{}", &kv, &kn, x).to_uppercase();
            for fachschaft in &mut self.fachschaften {
                if fachschaft.fach == fach1 {
                    fachschaft.lehrkraefte.push(kuerzel.clone());
                }
                if fachschaft.fach == fach2 {
                    fachschaft.lehrkraefte.push(kuerzel.clone());
                }
            }
            self.lul.push(LuL {
                id: x,
                kuerzel: kuerzel.clone(),
                mail: mail.clone(),
                nachname: String::from(nachname),
                vorname: String::from(vorname),
                fakultas: format!("{fach1},{fach2}"),
                seriennummer: Uuid::new_v4().to_string(),
            });
        }
    }

    pub(crate) fn generiere_sus(&mut self, nachnamen: &[&str], vornamen: &[&str]) {
        let mut rand = rand::rng();
        let mut sus_id_liste: Vec<u32> = Vec::new();
        for klasse in &mut self.klassen {
            for _ in 0..klasse.max_sus {
                let nachname = nachnamen
                    .get(rand.random_range(0..nachnamen.len() - 1))
                    .expect("Ungültiger Index")
                    .trim();
                let vorname = vornamen
                    .get(rand.random_range(0..vornamen.len() - 1))
                    .expect("Ungültiger Index")
                    .trim();
                let sus_count = self
                    .sus_ref_vec
                    .iter()
                    .filter(|x| x.vorname == vorname && x.nachname == nachname)
                    .count();
                let mail = if sus_count == 0 {
                    format!(
                        "{}{}@susmail.meine.schule",
                        vorname.substring(0, 3),
                        nachname.substring(0, 3)
                    )
                } else {
                    format!(
                        "{}{}{}@susmail.meine.schule",
                        vorname.substring(0, 3),
                        nachname.substring(0, 3),
                        sus_count
                    )
                };
                let mut gen_id = rand.random_range(120000..200000) as u32;
                while sus_id_liste.contains(&gen_id) {
                    gen_id = rand.random_range(120000..200000);
                }
                sus_id_liste.push(gen_id);
                if sus_count > 0 {
                    println!("Doppelter Name: {vorname} {nachname}, {gen_id}");
                }

                let sus = SuS {
                    id: gen_id,
                    mail,
                    vorname: String::from(vorname),
                    nachname: String::from(nachname),
                    username: format!(
                        "{}{}{}",
                        vorname.substring(0, 3),
                        nachname.substring(0, 3),
                        rand.random_range(0..34)
                    ),
                    elternmail: format!(
                        "{}.{}{}@eltern.meine.schule",
                        vorname.to_lowercase(),
                        nachname.to_lowercase(),
                        sus_count
                    ),
                    seriennumer: Uuid::new_v4().to_string(),
                };
                self.sus_ref_vec.push(sus.clone());
                klasse.sus.push(sus);
                self.suscount += klasse.max_sus;
            }
        }
    }

    pub(crate) fn generiere_klassen(&mut self) {
        let sek_eins = ["5", "6", "7", "8", "9", "10"];
        let sek_zwei = ["EF", "Q1", "Q2"];
        let moegliche_klassen = ["a", "b", "c", "d", "e", "f"];
        let klassen= moegliche_klassen.get(0..(self.anzahl_lul/27) as usize).unwrap();
        let mut rand = rand::rng();
        for stufe in sek_eins {
            for klasse in klassen {
                self.klassen.push(Klasse {
                    bezeichnung: format!("{stufe}{klasse}"),
                    max_sus: rand.random_range(20..30),
                    sus: Vec::new(),
                });
            }
        }
        let lower_bound=(self.anzahl_lul as f64*1.4) as u32;
        let upper_bound=(self.anzahl_lul as f64*1.7) as u32;
        for stufe in sek_zwei {
            self.klassen.push(Klasse {
                bezeichnung: stufe.to_string(),
                max_sus: rand.random_range(lower_bound..upper_bound),
                sus: Vec::new(),
            });
        }
    }

    fn extrahiere_stufe_aus_klasse(klasse: &str) -> String {
        let mut res = String::new();
        if klasse.is_empty() || klasse.len() > 3 {
            return String::from("Fehlerhafte Klasse");
        } else if klasse.len() == 2 {
            res = klasse.substring(0, 1).to_string();
        } else if klasse.len() == 3 {
            res = klasse.substring(0, 3).to_string();
        }
        res
    }
}

pub(crate) fn get_fachschaft_by_fach(fach: &str, fachschaften: &[Fachschaft]) -> i32 {
    for x in 0..fachschaften.len() {
        let fachschaft = match fachschaften.get(x) {
            Some(f) => f,
            None => return -1,
        };
        if fach == fachschaft.fach {
            return x as i32;
        }
    }
    -1
}

pub(crate) fn get_random_lehrer(fach: &str, luls: &Fachschaft) -> String {
    let mut fachlehrer: Vec<&str> = Vec::new();
    for line in &luls.lehrkraefte {
        fachlehrer.push(line.as_str());
    }
    assert!(
        !fachlehrer.is_empty(),
        "keine Lehrkraft für Fach {} gefunden",
        String::from(fach)
    );
    let random_lul = fachlehrer[rand::rng().random_range(0..fachlehrer.len())];
    String::from(random_lul)
}
