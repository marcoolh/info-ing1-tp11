
use std::io;

const PRIX_ADULTE: f32 = 9.0;
const PRIX_ENFANT: f32 = 5.0;
const PRIX_65A: f32 = 7.0;

fn menu() -> i32 {
    println!("\nMenu principal :");
    println!("1 - Voir les horaires");
    println!("2 - Tarifs");
    println!("3 - Réserver");
    println!("0 - Quitter");
    println!("Entrez votre choix : ");

    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("erreur de lecture");

    input.trim().parse().expect("pas un nombre")
}

fn horaires() {
    println!("\nSéances planifiées :");
    println!("14h00, 17h30, 20h45");
}

fn tarifs() {
    println!("\nTarifs :");
    println!("9€ par personne, 5€ pour les moins de 14 ans, 7€ pour les 65 ans et plus");
    println!("Une réduction de 10% s'applique pour les groupes de 5 personnes ou plus.");
}

fn prix_pers(age: i32) -> f32 {
    if age == 0 {
        0.0
    } else if age < 14 {
        PRIX_ENFANT
    } else if age >= 65 {
        PRIX_65A
    } else {
        PRIX_ADULTE
    }
}

fn reservation() {
    let mut total: f32 = 0.0;
    let mut age: i32;
    let mut pers_n: i32 = 0;

    println!("\nRéserver :");
    print!("Entrer l'âge de la première personne: ");
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("erreur de lecture");
    age = input.trim().parse().expect("pas un nombre");
    total += prix_pers(age);
    loop {
        print!("Entrer l'âge de la personne (0 pour terminer) : ");

        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("erreur de lecture");

        age = input.trim().parse().expect("pas un nombre");

        if age == 0 {
            break;
        }

        total += prix_pers(age);
        pers_n += 1;
    }

    if pers_n >= 5 {
        total *= 0.9;
    }

    println!("Nombre de personnes : {}", pers_n);
    println!("Total à payer : {}€", total);
}

fn main() {
    let mut choix = -1;

    while choix != 0 {
        choix = menu();

        match choix {
            1 => horaires(),
            2 => tarifs(),
            3 => reservation(),
            0 => println!("Au revoir !"),
            _ => println!("Choix invalide."),
        }
    }
}
