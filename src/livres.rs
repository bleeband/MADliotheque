use crate::utils::{lire_chaine, lire_nombre};

pub struct Livre {
    pub titre: String,
    pub auteur: String,
    pub annee: u32,
    pub pages: u32,
    pub genre: Genre,
    pub statut: Statut,
}

pub enum Genre {
    Roman,
    Science,
    Informatique,
    Histoire,
    Autre,
}

pub enum Statut {
    Disponible,
    Emprunte,
}

pub trait Affichable {
    fn afficher(&self);
}

impl Affichable for Livre {
    fn afficher(&self) {
        println!("Titre :   {}", self.titre);
        println!("Auteur :  {}", self.auteur);
        println!("Année :   {}", self.annee);
        println!("Pages :   {}", self.pages);
        println!("Genre :   {}", afficher_genre(&self.genre));
        println!("Statut :  {}", afficher_statut(&self.statut));
        println!("");
        println!("====================================");
    }
}

// Fonctions affichage générique
pub fn afficher_element<T: Affichable>(element: &T) {
    element.afficher();
}

// Fonctions pour afficher les genres
pub fn afficher_genre(genre: &Genre) -> &str {
    match genre {
        Genre::Roman => "Roman",
        Genre::Science => "Science",
        Genre::Informatique => "Informatique",
        Genre::Histoire => "Histoire",
        Genre::Autre => "Autre",
    }
}

// Fonctions pour afficher les statuts
pub fn afficher_statut(statut: &Statut) -> &str {
    match statut {
        Statut::Disponible => "Disponible",
        Statut::Emprunte => "Emprunté",
    }
}

// Fonction pour initialiser les livres de départ
pub fn livres_de_depart() -> Vec<Livre> {
    vec![
        Livre {
            titre: String::from("Le Petit Prince"),
            auteur: String::from("Antoine de Saint-Exupéry"),
            annee: 1943,
            pages: 96,
            genre: Genre::Roman,
            statut: Statut::Disponible,
        },
        Livre {
            titre: String::from("Programmation Rust"),
            auteur: String::from("Équipe Rust"),
            annee: 2021,
            pages: 320,
            genre: Genre::Informatique,
            statut: Statut::Emprunte,
        },
        Livre {
            titre: String::from("Une brève histoire du temps"),
            auteur: String::from("Stephen Hawking"),
            annee: 1988,
            pages: 256,
            genre: Genre::Science,
            statut: Statut::Disponible,
        },
        Livre {
            titre: String::from("Sapiens : Une brève histoire de l'humanité"),
            auteur: String::from("Yuval Noah Harari"),
            annee: 2011,
            pages: 443,
            genre: Genre::Histoire,
            statut: Statut::Disponible,
        },
        Livre {
            titre: String::from("Le Guide du voyageur galactique"),
            auteur: String::from("Douglas Adams"),
            annee: 1979,
            pages: 224,
            genre: Genre::Roman,
            statut: Statut::Emprunte,
        },
    ]
}

// Fonctions pour afficher les livres
pub fn afficher_tous_les_livres(livres: &Vec<Livre>) {
    if livres.is_empty() {
        println!("Aucun livre dans la MADliothèque.");
        return;
    }

    println!();
    println!("=== Liste des livres ===");
    println!("");

    for (index, livre) in livres.iter().enumerate() {
        println!();
        println!("{}. {}", index + 1, livre.titre);
        afficher_element(livre);
    }
}

// Fonctions pour ajouter
pub fn ajouter_livre(livres: &mut Vec<Livre>) {
    println!();
    println!("=== Ajouter un livre ===");
    println!("");

    let titre = lire_chaine("Titre : ");
    let auteur = lire_chaine("Auteur : ");
    let annee = lire_nombre("Année de publication : ");
    let pages = lire_nombre("Nombre de pages : ");
    let genre = choisir_genre();
    let statut = choisir_statut();

    let livre = Livre {
        titre,
        auteur,
        annee,
        pages,
        genre,
        statut,
    };

    livres.push(livre);

    println!("Livre ajouté avec succès.");
}

// Fonctions pour rechercher
pub fn rechercher_livre(livres: &Vec<Livre>) {
    println!();
    println!("=== Rechercher un livre ===");
    println!("");

    let recherche = lire_chaine("Entrez un titre ou une partie du titre : ");
    let recherche = recherche.to_lowercase();

    let mut trouve = false;

    for livre in livres {
        if livre.titre.to_lowercase().contains(&recherche) {
            println!();
            afficher_element(livre);
            trouve = true;
        }
    }

    if !trouve {
        println!("Aucun livre trouvé avec cette recherche.");
    }
}

// Fonctions pour modifier le statut
pub fn modifier_statut(livres: &mut Vec<Livre>) {
    if livres.is_empty() {
        println!("Aucun livre à modifier.");
        return;
    }

    println!();
    println!("=== Modifier le statut d'un livre ===");
    println!("");

    for (index, livre) in livres.iter().enumerate() {
        println!("{}. {} - {}", index + 1, livre.titre, afficher_statut(&livre.statut));
    }
    println!("");
    let choix = lire_nombre("Numéro du livre à modifier : ");
    println!("");
    if choix == 0 || choix as usize > livres.len() {
        println!("Numéro invalide.");
        return;
    }

    let index = (choix - 1) as usize;

    livres[index].statut = match livres[index].statut {
        Statut::Disponible => Statut::Emprunte,
        Statut::Emprunte => Statut::Disponible,
    };

    println!(
        "Nouveau statut de \"{}\" : {}",
        livres[index].titre,
        afficher_statut(&livres[index].statut)
    );
}

// Fonctions pour afficher les statistiques
pub fn afficher_statistiques(livres: &Vec<Livre>) {
    println!();
    println!("=== Statistiques ===");
    println!("");

    let (nombre_livres, total_pages, moyenne_pages) = calculer_statistiques(livres);

    let mut livres_disponibles = 0;
    let mut livres_empruntes = 0;

    for livre in livres {
        match livre.statut {
            Statut::Disponible => livres_disponibles += 1,
            Statut::Emprunte => livres_empruntes += 1,
        }
    }

    println!("Nombre total de livres     : {}", nombre_livres);
    println!("Nombre total de pages      : {}", total_pages);
    println!("Moyenne de pages           : {:.0}", moyenne_pages);
    println!("Livres disponibles         : {}", livres_disponibles);
    println!("Livres empruntés           : {}", livres_empruntes);
}

// Fonctions utilitaires pour les statistiques
fn calculer_statistiques(livres: &Vec<Livre>) -> (usize, u32, f64) {
    let nombre_livres = livres.len();
    let mut total_pages = 0;

    for livre in livres {
        total_pages += livre.pages;
    }

    let moyenne_pages = if nombre_livres == 0 {
        0.0
    } else {
        total_pages as f64 / nombre_livres as f64
    };

    (nombre_livres, total_pages, moyenne_pages)
}

// Fonctions utilitaires pour choisir le genre
fn choisir_genre() -> Genre {
    loop {
        println!();
        println!("Choisissez un genre :");
        println!("1. Roman");
        println!("2. Science");
        println!("3. Informatique");
        println!("4. Histoire");
        println!("5. Autre");
        println!("");

        let choix = lire_nombre("Votre choix : ");

        match choix {
            1 => return Genre::Roman,
            2 => return Genre::Science,
            3 => return Genre::Informatique,
            4 => return Genre::Histoire,
            5 => return Genre::Autre,
            _ => println!("Choix invalide."),
        }
    }
}

// Fonction pour choisir le statut
fn choisir_statut() -> Statut {
    loop {
        println!();
        println!("Choisissez un statut :");
        println!("1. Disponible");
        println!("2. Emprunté");
        println!("");

        let choix = lire_nombre("Votre choix : ");

        match choix {
            1 => return Statut::Disponible,
            2 => return Statut::Emprunte,
            _ => println!("Choix invalide."),
        }
    }
}
