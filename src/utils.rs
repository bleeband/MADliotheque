use std::io::{self, Write};

// Fonction pour lire une chaîne de caractères de l'utilisateur
pub fn lire_chaine(message: &str) -> String {
    print!("{}", message);
    io::stdout().flush().expect("Erreur lors du flush");

    let mut entree = String::new();
    io::stdin().read_line(&mut entree).expect("Erreur de lecture");

    entree.trim().to_string()
}

// Fonction pour lire un nombre entier de l'utilisateur
pub fn lire_nombre(message: &str) -> u32 {
    loop {
        let entree = lire_chaine(message);

        match entree.parse::<u32>() {
            Ok(nombre) => return nombre,
            Err(_) => println!("Veuillez entrer un nombre valide."),
        }
    }
}
