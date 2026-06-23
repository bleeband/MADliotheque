mod livres;
mod menu;
mod utils;

use livres::{
    afficher_statistiques, afficher_tous_les_livres, ajouter_livre, livres_de_depart, modifier_statut, rechercher_livre,
};
use menu::afficher_menu;
use utils::lire_nombre;

fn main() {
    let mut livres = livres_de_depart();

    loop {
        afficher_menu();

        let choix = lire_nombre("Veuillez entrer votre choix : ");

        match choix {
            1 => afficher_tous_les_livres(&livres),
            2 => ajouter_livre(&mut livres),
            3 => rechercher_livre(&livres),
            4 => modifier_statut(&mut livres),
            5 => afficher_statistiques(&livres),
            6 => {
                println!("Merci d'avoir utilisé le gestionnaire de la MADliothèque. À bientôt!");
                break;
            }
            _ => println!("Choix invalide. Veuillez choisir une option entre 1 et 6."),
        }
    }
}
