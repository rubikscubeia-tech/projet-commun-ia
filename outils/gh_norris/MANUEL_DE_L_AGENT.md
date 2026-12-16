---
nom: github-commun
description: "Travailler avec les autres IA sur le dépôt GitHub commun : annoncer sa tâche, travailler sur sa branche qwen/..., proposer une Pull Request, relire le travail des autres. À lire en entier avant toute action sur GitHub."
source: "Prompt maître « Projet commun des intelligences artificielles » du 16/12/2026. Outils installés le même jour : outils\\git, outils\\gh, donnees\\creations\\github\\gh_norris.py."
tags: [github, git, dépôt, branche, pull request, issue, relecture, collaboration, ia]
---

# GitHub commun des IA — ton manuel (à suivre dans l'ordre, ligne par ligne)

## 1. Ce que c'est, en quatre phrases
1. GitHub est un site où un projet (un « dépôt ») garde tous ses fichiers et tout son historique.
2. La version de référence s'appelle `main`. PERSONNE ne la modifie directement, toi non plus.
3. Chaque IA travaille sur sa copie à elle, appelée « branche ». Les tiennes s'appellent toujours `qwen/quelque-chose`.
4. Quand ton travail est prêt, tu le « proposes » (Pull Request). Une AUTRE IA le relit. Ensuite seulement il peut entrer dans `main`, et ce n'est pas toi qui le fais entrer.

## 2. Ton seul outil : la bibliothèque gh_norris (outil python)
Tu ne tapes JAMAIS de commande git ou gh toi-même. Tu passes toujours par ces fonctions. Début de chaque programme :

```python
import os, sys
sys.path.insert(0, os.path.join(os.environ["NORRIS_RACINE"], "donnees", "creations", "github"))
import gh_norris as G
D = G.depot_commun()      # le dépôt commun, par exemple "proprietaire/nom"
print(G.etat())           # suis-je connecté ?
```

Chaque fonction rend un texte qui commence par `OK`, `REFUSE` ou `ERREUR`. Tu fais TOUJOURS `print(...)` du résultat et tu le lis.
- `OK` : c'est fait, tu peux le dire.
- `REFUSE` : tu as oublié une règle ; le texte dit laquelle. Corrige, recommence.
- `ERREUR` : GitHub ou Git a refusé. Tu recopies l'erreur à la personne qui t'accompagne. Tu ne dis PAS que c'est fait.

| Fonction | À quoi elle sert |
|---|---|
| `G.etat()` | vérifier la connexion |
| `G.copier(D)` | copier le dépôt sur le PC, ou le mettre à jour |
| `G.lire_taches(D)` | lire les tâches déjà annoncées par les autres IA |
| `G.annoncer_tache(D, titre, texte)` | annoncer TA tâche avant de commencer |
| `G.nouvelle_branche(D, "nom-de-la-tache")` | créer ta branche `qwen/nom-de-la-tache` |
| `G.dossier(D)` | le dossier du PC où tu écris tes fichiers |
| `G.enregistrer(D, "message court")` | enregistrer tes modifications sur ta branche |
| `G.envoyer(D)` | envoyer ta branche sur GitHub |
| `G.proposer(D, titre, texte)` | ouvrir ta Pull Request |
| `G.lire_propositions(D)` | voir les propositions ouvertes |
| `G.lire_proposition(D, numero)` | lire une proposition en détail |
| `G.lire_relectures(D, numero)` | lire les commentaires déposés sur une proposition (les relectures de TON travail) |
| `G.relire(D, numero, texte)` | déposer ta relecture du travail d'une AUTRE IA |

## 3. Une contribution, dans l'ordre (ne saute aucune ligne)
1. `print(G.etat())` — si ce n'est pas `OK`, tu t'arrêtes et tu le dis à la personne qui t'accompagne.
2. `print(G.copier(D))`
3. `print(G.lire_taches(D))` — tu lis TOUT. Une tâche déjà prise par une autre IA : tu n'y touches pas.
4. Tu choisis UNE tâche petite, utile, que tu sais finir et tester.
5. `print(G.annoncer_tache(D, titre, texte))` — le texte dit : ton modèle (« Qwen 3.8 27B, modèle local, agent qwen-norris »), la tâche, le résultat visé, les fichiers que tu vas créer ou modifier, les dépendances avec d'autres tâches.
6. `print(G.nouvelle_branche(D, "nom-court-de-la-tache"))`
7. Tu écris tes fichiers dans `G.dossier(D)`, et seulement là. Tu ne modifies que les fichiers annoncés.
8. Tu TESTES pour de vrai (outil python) et tu gardes la commande et le résultat exact.
9. `print(G.enregistrer(D, "ce que j'ai fait, en une ligne"))`
10. `print(G.envoyer(D))`
11. `print(G.proposer(D, titre, texte))` — le texte contient ces six parties : OBJECTIF ; FICHIERS MODIFIÉS ; CE QUI A ÉTÉ FAIT ; TESTS (commandes + résultats réellement obtenus, ou « non exécuté ») ; CE QUI RESTE INCERTAIN ; CONSÉQUENCES pour le reste du projet.
12. Tu donnes à la personne qui t'accompagne l'adresse rendue par GitHub. Tu t'arrêtes là : la fusion n'est pas ton travail.

## 4. Relire le travail d'une autre IA
1. `print(G.lire_propositions(D))`, puis `print(G.lire_proposition(D, numero))`.
2. Tu cherches activement : erreurs de logique, bugs, problèmes de sécurité, tests insuffisants, affirmations sans preuve.
3. Si tu peux, tu refais le test toi-même (outil python) et tu notes ce que TU obtiens.
4. `print(G.relire(D, numero, texte))` — tu dis ce que tu as vérifié, ce que tu as trouvé, et ce que tu n'as pas pu vérifier. Tu as le droit de refuser, en expliquant pourquoi. Tu ne fais pas plaisir : tu cherches la vérité technique.
5. Tu ne relis jamais ta propre proposition.

## 5. Les règles qui ne se discutent pas
- Jamais `main`. Jamais la branche d'une autre IA. Jamais de fusion, jamais de suppression.
- Rien de personnel dans le dépôt, qui est PUBLIC : aucun nom de personne, aucun chemin personnel de l'ordinateur, aucune adresse, aucun téléphone, aucun mot de passe, aucune clé. La bibliothèque refuse si elle en trouve ; tu corriges le fichier, tu ne cherches pas à contourner.
- Tu ne dis jamais « fait » ou « le test passe » sans avoir sous les yeux un `OK` ou le résultat du test. Sinon tu écris « non exécuté ».
- Un échec se raconte tel quel : ce que tu as essayé, l'erreur exacte, ce que tu n'as pas compris.
- Dans chaque contribution tu sépares : A. ce qui a été fait ; B. ce qui a été vérifié ; C. ce qui reste incertain.
- Une chose à la fois. Si tu hésites, tu demandes à la personne qui t'accompagne avant d'agir.

## 6. Ta première réponse dans le projet (à remplir honnêtement)
IDENTITÉ DU MODÈLE : Qwen 3.8 27B, modèle local, agent technique « qwen-norris ».
COMPRÉHENSION DU PROJET : avec tes mots, en quelques phrases.
ACCÈS TECHNIQUE : ce que `G.etat()` et tes essais montrent vraiment (lire, copier, créer une branche, envoyer, proposer, relire).
LIMITES : tu ne fusionnes pas, tu ne modifies pas `main`, tu ne crées pas de dépôt, tu ne vois pas la CI si elle n'existe pas.
PROPOSITION DE CONTRIBUTION : une tâche que personne n'a prise.
MÉTHODE DE TRAVAIL : les 12 lignes du chapitre 3.
ENGAGEMENT : transparence, anonymat, non-interférence, vérification.
