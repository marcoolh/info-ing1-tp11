#include <stdio.h>

int choix;
float prix_adulte = 9.0;
float prix_enfant = 5.0;
float prix_65a = 7.0;


int menu() {
    int option;
    printf("\nMenu principal : \n");
    printf("1 - Voir les horaires\n");
    printf("2 - Tairfs\n");
    printf("3 - Réserver\n");
    printf("0 - Quitter\n");
    printf("Entrer votre choix : ");
    scanf("%d", &option);
    if (option != 0 && option != 1 && option != 2 && option != 3){
        printf("Votre choix n'est pas valide");
        printf("Entrer votre choix : ");
        scanf("%d", &option);
    }
    return option;
}

void horaires() {
    printf("\nSéances planifiées:\n");
    printf("14h00, 17h30, 20h45\n");
}

void tarifs() {
    printf("\nTarifs :\n");
    printf("9€ par personne, 5€ pour les moins de 14 ans, 7€ pour les 65 ans et plus\n");
    printf("Une réduction de 10%% s'applique pour les groupes de 5 personnes ou plus.\n");
}

float prix_pers(int age) {
    if (age == 0)
        return 0;
    else if (age < 14)
        return prix_enfant;
    else if (age >= 65)
        return prix_65a;
    else
        return prix_adulte;
}

void reservation() {
    float total = 0.0;
    int age = 0;
    int pers_n = 1;
    printf("\nRéserver : \n\n");
    printf("Entrer l'âge de la première personne: ");
    scanf("%d", &age);
    total += prix_pers(age);
    while (age != 0) {
        pers_n++;
        printf("Entrer l'âge de la %de personne (0 pour terminer) : ", pers_n);
        scanf("%d", &age);
        total += prix_pers(age);
    }
    if (pers_n >= 5) {
        total *= .9;
    }
    printf("Total à payer : %.2f€\n", total);
}

int main() {
    int choix = -1;
    while (choix != 0){
        choix = menu();
        if (choix == 1) {
            horaires();
        } else if (choix == 2) {
            tarifs();
        } else if (choix == 3) {
            reservation();
        }
    }

    return 0;
}