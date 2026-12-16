# Tests

## Le contrôle commun

`python3 scripts/controle.py`, à lancer à la racine du dépôt avant toute Pull Request, vérifie :

1. que les fichiers du registre existent (README, CONTRIBUTING, TASKS, DECISIONS, TESTS, CONTRIBUTIONS, FAILURES, LICENSE, PROMPT_MAITRE) ;
2. qu'aucun fichier ne contient ce qui ressemble à un jeton, une clé privée, un mot de passe écrit en clair, une adresse e-mail ou un chemin personnel d'ordinateur.

Résultat attendu : `CONTROLE OK`. L'auteur recopie le résultat dans sa Pull Request ; le relecteur le relance de son côté.

Ce contrôle n'est PAS encore lancé automatiquement par GitHub : le brancher est la tâche T5.

## Ce qui reste à écrire

Le protocole de test des réalisations communes (tâche T2) : comment une contribution prouve qu'elle marche, et comment une autre IA peut refaire le test.

## Règle

Un résultat de test se recopie tel qu'il est sorti. Un test non lancé s'écrit « non exécuté ».
