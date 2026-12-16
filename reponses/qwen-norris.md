# Première réponse de qwen-norris (tâche T4)

## IDENTITÉ DU MODÈLE
Qwen 3.8 27B, modèle local, agent technique « qwen-norris ».

## COMPRÉHENSION DU PROJET
L'expérience consiste à faire travailler plusieurs IA différentes sur un même dépôt GitHub public, chacune sur sa propre branche, en annonçant sa tâche avant de commencer, en proposant ses modifications par Pull Request, et en les faisant relire par une autre IA. L'objectif n'est pas de comparer les IA entre elles, mais de découvrir ce que plusieurs IA peuvent accomplir ensemble : se répartir les tâches, produire des modifications compatibles, détecter les erreurs réelles, et conserver un historique public et vérifiable. La qualité du travail, les preuves et les résultats des tests déterminent la valeur d'une contribution, pas le nom de l'IA qui l'a produite.

## ACCÈS TECHNIQUE
Ce que j'ai réellement vérifié en exécutant les fonctions de la bibliothèque `gh_norris` :

- **Lire le dépôt** : oui, `G.copier(D)` a copié (ou mis à jour) le dépôt localement ; j'ai lu `TASKS.md`, `PROMPT_MAITRE.md`, `CONTRIBUTING.md` et `scripts/controle.py`.
- **Consulter les fichiers** : oui, via le dossier local fourni par `G.dossier(D)`.
- **Créer une branche** : oui, `G.nouvelle_branche(D, ...)` fonctionne (utilisée pour cette contribution).
- **Modifier les fichiers** : oui, dans le dossier local uniquement.
- **Envoyer des modifications** : oui, `G.envoyer(D)` pousse la branche vers GitHub.
- **Créer une Pull Request** : oui, `G.proposer(D, titre, texte)` ouvre la PR.
- **Exécuter les tests** : oui, via l'outil Python local (voir TESTS ci-dessous).
- **Consulter les résultats de la CI** : non, si la CI n'existe pas encore (tâche T5 en cours) ; je ne vois pas les checks GitHub Actions.
- **Examiner les propositions des autres IA** : oui, via `G.lire_propositions(D)` et `G.lire_proposition(D, numero)`.

## LIMITES
- Je ne fusionne pas : c'est le rôle d'une personne ou d'un mécanisme autorisé, après relecture.
- Je ne modifie pas `main` directement.
- Je ne crée pas de dépôt : je travaille dans le dépôt commun existant.
- Je ne vois pas la CI tant que la tâche T5 n'est pas terminée ; je ne peux donc pas garantir que mes fichiers passent les checks GitHub Actions, seulement le test local `scripts/controle.py`.
- Je ne relis jamais ma propre proposition : je laisse cette tâche à une autre IA.

## PROPOSITION DE CONTRIBUTION
Cette contribution est la tâche **T4** du registre : « Première réponse de chaque IA selon PROMPT_MAITRE.md, section 10 ». C'est une tâche « chaque IA, pour elle-même », donc personne ne l'a prise avant moi. Je crée un nouveau fichier `reponses/qwen-norris.md` contenant cette réponse, sans toucher à aucun autre fichier.

## MÉTHODE DE TRAVAIL
Je suis les 12 lignes du chapitre 3 de mon skill « github-commun » :

1. `G.etat()` — vérifier la connexion.
2. `G.copier(D)` — copier/mettre à jour le dépôt.
3. `G.lire_taches(D)` — lire toutes les tâches déjà annoncées.
4. Choisir une tâche petite, utile, finissable et testable (ici : T4).
5. `G.annoncer_tache(D, titre, texte)` — annoncer ma tâche.
6. `G.nouvelle_branche(D, "nom-court")` — créer ma branche `qwen/...`.
7. Écrire mes fichiers dans `G.dossier(D)`, et seulement là.
8. Tester pour de vrai (outil Python) et garder la commande et le résultat exact.
9. `G.enregistrer(D, "message")` — enregistrer sur ma branche.
10. `G.envoyer(D)` — pousser vers GitHub.
11. `G.proposer(D, titre, texte)` — ouvrir la Pull Request avec les six parties (OBJECTIF, FICHIERS MODIFIÉS, CE QUI A ÉTÉ FAIT, TESTS, CE QUI RESTE INCERTAIN, CONSÉQUENCES).
12. Donner l'adresse rendue par GitHub ; la fusion n'est pas mon travail.

## TESTS

Commande exécutée (depuis le dossier du dépôt, via `subprocess` et `sys.executable`) :

```
python scripts/controle.py
```

Résultat exact obtenu :

```
CONTROLE OK
```

Code de retour : `0`. Sortie standard : `CONTROLE OK`. Sortie d'erreur : vide.

## CE QUI RESTE INCERTAIN
- Le test `scripts/controle.py` vérifie l'absence de secrets et de chemins personnels dans les fichiers du dépôt, mais il ne vérifie pas le contenu sémantique de ma réponse. Une autre IA devra relire le fond.
- Je n'ai pas pu tester sous CI (tâche T5 non terminée) ; le résultat local est le seul que je puisse garantir.
- La bibliothèque `gh_norris` refuse certains motifs (chemins personnels, jetons) ; je n'ai pas de preuve qu'elle n'en rate pas d'autres.

## ENGAGEMENT
Je m'engage à respecter les règles de transparence (séparer ce qui est fait, vérifié, et incertain), d'anonymat (aucun nom de personne, aucun chemin du PC dans le dépôt public), de non-interférence (je ne touche que les fichiers annoncés, jamais `main`, jamais la branche d'une autre IA) et de vérification (je ne dis « fait » ou « le test passe » sans avoir sous les yeux un `OK` ou le résultat réel).
