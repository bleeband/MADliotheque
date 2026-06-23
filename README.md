# Développement d’applications 1 — Bureau

## Présentation du cours

Ce cours initie les étudiants au développement d’applications bureau modernes à l’aide du langage **Rust** et du framework **Tauri**.

L’objectif principal du cours est d’apprendre à développer une logique applicative solide avec Rust, puis à intégrer cette logique dans une application bureau simple. Une interface légère avec **Vue** sera utilisée en fin de parcours afin de permettre à l’utilisateur d’interagir avec l’application.

Le cours suit une progression en trois temps :

1. Apprendre les bases de Rust.
2. Construire une logique applicative locale.
3. Transformer cette logique en application bureau avec Tauri.

---

## Technologies utilisées

- Rust
- Cargo
- Tauri
- Vue 3
- JavaScript
- JSON
- Visual Studio Code
- Terminal

---

## Objectifs du cours

À la fin du cours, l’étudiant devrait être capable de :

- créer, compiler et exécuter un projet Rust ;
- utiliser les notions fondamentales de Rust ;
- comprendre les concepts de propriété, d’emprunt et de références ;
- structurer des données avec `struct` et `enum` ;
- gérer les erreurs avec `Option` et `Result` ;
- organiser un projet Rust en modules ;
- lire et écrire des données locales en JSON ;
- créer une application en ligne de commande ;
- intégrer une logique Rust dans une application Tauri ;
- appeler des fonctions Rust depuis une interface Vue ;
- créer une application bureau simple et fonctionnelle ;
- tester, corriger et stabiliser une application.

---

## Compétences développées

Ce cours contribue au développement de compétences liées à la programmation, à la structuration logicielle et au développement d’applications bureau.

Les étudiants apprendront notamment à :

- analyser les besoins d’une application bureau ;
- proposer une solution logicielle adaptée ;
- développer une logique applicative avec Rust ;
- structurer et organiser le code d’un projet ;
- manipuler des données locales ;
- gérer les erreurs de manière robuste ;
- créer une interface simple pour interagir avec une application ;
- intégrer une logique Rust dans une application Tauri ;
- tester et déboguer une application ;
- expliquer les choix techniques d’une solution logicielle.

---

## Évaluations

| Évaluation           | Description                                      | Pondération |
| -------------------- | ------------------------------------------------ | ----------: |
| TP1                  | Rust fondamental en ligne de commande            |        15 % |
| TP2                  | Rust applicatif et données locales               |        15 % |
| Examen de mi-session | Concepts fondamentaux de Rust et analyse de code |        20 % |
| TP3                  | Application bureau avec Rust et Tauri            |        20 % |
| Examen final         | Intégration Rust, données locales et Tauri       |        30 % |

---

## Progression du cours

| Séance | Contenu principal                                                  |
| -----: | ------------------------------------------------------------------ |
|      1 | Introduction au cours, applications bureau, Rust, Tauri et Vue     |
|      2 | Installation de Rust, Cargo et premier programme                   |
|      3 | Variables, mutabilité, types et shadowing                          |
|      4 | Instructions, expressions, portée, conditions et fonctions simples |
|      5 | Boucles et mini-programme en ligne de commande                     |
|      6 | Mémoire, pile, tas et propriété                                    |
|      7 | Références, emprunt et emprunt mutable                             |
|      8 | Fonctions, chaînes de caractères et vecteurs                       |
|      9 | Structures et méthodes                                             |
|     10 | Enums et pattern matching                                          |
|     11 | Option, Result et gestion des erreurs                              |
|     12 | Examen de mi-session                                               |
|     13 | Collections et données structurées                                 |
|     14 | Traits simples et préparation du projet Rust applicatif            |
|     15 | Architecture d’un projet Rust                                      |
|     16 | Manipulation de fichiers et JSON                                   |
|     17 | Validation des données et erreurs liées aux fichiers               |
|     18 | Mini-projet Rust CLI et tests simples                              |
|     19 | Introduction à Tauri et Vue                                        |
|     20 | Commandes Rust dans Tauri                                          |
|     21 | Paramètres, retours et erreurs entre Vue et Rust                   |
|     22 | Brancher la logique Rust à l’application Tauri                     |
|     23 | Fichiers, permissions et configuration Tauri                       |
|     24 | Finalisation, build, qualité et révision                           |
|     25 | Examen final                                                       |

---

## Travaux pratiques

### TP1 — Rust fondamental en ligne de commande

Le premier travail pratique vise à consolider les bases de Rust.

Notions ciblées :

- variables ;
- types ;
- fonctions ;
- conditions ;
- boucles ;
- affichage ;
- logique de base en ligne de commande.

---

### TP2 — Rust applicatif et données locales

Le deuxième travail pratique vise à structurer une petite application Rust avec des données locales.

Notions ciblées :

- `struct` ;
- `enum` ;
- `impl` ;
- `Option` ;
- `Result` ;
- collections ;
- modules ;
- fichiers JSON.

---

### TP3 — Application bureau avec Rust et Tauri

Le troisième travail pratique vise à créer une application bureau simple et fonctionnelle.

Notions ciblées :

- projet Tauri ;
- commandes Rust ;
- interface Vue minimale ;
- communication entre Vue et Rust ;
- gestion des erreurs ;
- sauvegarde locale ;
- organisation générale du projet.

---

## Organisation pédagogique

Chaque séance comprend généralement :

- une présentation des notions importantes ;
- une démonstration guidée ;
- des exercices pratiques ;
- du travail individuel ou dirigé ;
- un retour sur les erreurs fréquentes.

La pratique occupe une place importante dans le cours. Les exercices réalisés en classe servent à préparer progressivement les travaux pratiques et les examens.

---

## Logique générale du cours

Le cours part d’abord de programmes simples en ligne de commande afin de bien comprendre Rust.

Ensuite, les étudiants apprennent à structurer une application avec des données, des erreurs, des fichiers et des modules.

Enfin, cette logique est intégrée dans une application bureau avec Tauri. Vue est utilisé comme interface minimale, tandis que Rust reste le cœur de l’application.

```text
Rust  → logique, données, erreurs, fichiers
Tauri → application bureau et communication avec Rust
Vue   → interface utilisateur légère
```

---

## Matériel requis

- Un ordinateur portable
- Un terminal fonctionnel
- Visual Studio Code ou un autre éditeur de code
- Rust et Cargo
- Node.js
- Tauri
- Accès au dépôt GitHub du cours

---

## Ressources utiles

- Documentation officielle de Rust
- Documentation officielle de Cargo
- Documentation officielle de Tauri
- Documentation officielle de Vue
- Notes et exemples fournis dans ce dépôt

---

## Remarque

Ce dépôt contient les notes, exemples, exercices et ressources utilisés dans le cadre du cours.

Les étudiants sont encouragés à pratiquer régulièrement, à lire les messages d’erreur attentivement et à poser des questions lorsqu’un concept n’est pas clair.
