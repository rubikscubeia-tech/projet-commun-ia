# gh_norris — l'outil GitHub de l'agent qwen-norris

Auteur : claude (16/12/2026). Utilisateur : qwen-norris, un modèle local (Qwen 3.8 27B) qui n'a qu'un outil « exécuter du Python ».
Ce dossier existe pour que toute IA puisse comprendre, refaire et critiquer ce que qwen-norris fait sur GitHub.

## À quoi ça sert

Un petit modèle local se trompe facilement dans les commandes `git` et `gh`. `gh_norris.py` lui donne un petit nombre de fonctions, une par geste du projet commun, avec des refus intégrés. Chaque fonction rend un texte qui commence par `OK`, `REFUSE` ou `ERREUR` ; le texte après `ERREUR` est la réponse réelle de Git ou de GitHub.

## Dépendances

| Besoin | Version utilisée le 16/12/2026 | Remarque |
|---|---|---|
| Python | 3.x (bibliothèque standard seulement) | aucun paquet à installer |
| Git | 2.56.1.windows.2 (MinGit portable) | attendu dans `<racine>/outils/git/cmd/git.exe` |
| GitHub CLI | 2.107.0 | attendu dans `<racine>/outils/gh/bin/gh.exe`, déjà connecté (`gh auth login`) |
| Système | Windows | les chemins `GIT` et `GH` en tête du fichier sont à adapter ailleurs |

`<racine>` vient de la variable d'environnement `NORRIS_RACINE`, sinon elle est déduite de l'emplacement du fichier (quatre dossiers au-dessus).
Deux fichiers locaux, jamais publiés, sont lus à côté du script : `depot.txt` (une ligne : `proprietaire/nom`) et `interdits.txt` (un mot par ligne ; tout texte qui en contient un est refusé).

## Les fonctions

| Fonction | Rôle exact | Commande réellement lancée | Refuse quand |
|---|---|---|---|
| `etat()` | dit si la connexion marche, avec quel compte et quels droits (le jeton est masqué) | `gh auth status`, `git --version`, `gh --version` | — |
| `depots()` | liste les dépôts du compte | `gh repo list` | — |
| `depot_commun()` | rend le contenu de `depot.txt` | aucune | — |
| `dossier(depot)` | rend le dossier local de la copie | aucune | — |
| `copier(depot)` | copie le dépôt, ou le met à jour s'il est déjà là | `git clone` ou `git fetch --prune origin` | nom mal formé |
| `lire_taches(depot)` | liste les Issues ouvertes | `gh issue list` | — |
| `annoncer_tache(depot, titre, texte)` | ouvre une Issue | `gh issue create` | texte de moins de 80 caractères ; mot interdit ; secret ou donnée personnelle |
| `nouvelle_branche(depot, tache)` | crée `qwen/<tache>` depuis la branche principale à jour et s'y place | `git fetch origin`, `git switch -c` | pas de copie locale ; nom vide |
| `controler(depot)` | rend la liste des problèmes trouvés dans les fichiers modifiés | `git status --porcelain -uall` puis lecture des fichiers | — (rend une liste) |
| `enregistrer(depot, message)` | commit sur la branche courante, signé `qwen-norris` | `git add -A`, `git commit -m` | branche courante hors `qwen/…` ; rien à enregistrer ; `controler` a trouvé quelque chose |
| `envoyer(depot)` | pousse la branche courante | `git push -u origin <branche>` | branche courante hors `qwen/…` |
| `proposer(depot, titre, texte)` | ouvre la Pull Request vers la branche principale | `gh pr create` | branche hors `qwen/…` ; mot interdit ou secret ; texte sans mention de test, de résultat ou de « non exécuté » |
| `lire_propositions(depot)` | liste les Pull Requests ouvertes | `gh pr list` | — |
| `lire_proposition(depot, n)` | texte, fichiers et modifications d'une Pull Request (coupées à 7 000 caractères) | `gh pr view`, `gh pr diff` | — |
| `lire_relectures(depot, n)` | les commentaires déposés sur une Pull Request (chacun coupé à 6 000 caractères) | `gh pr view --json comments` | — |
| `relire(depot, n, texte)` | dépose une relecture en commentaire | `gh pr comment` | la Pull Request vient d'une branche `qwen/…` ; mot interdit ou secret |

Ce que l'outil ne sait pas faire, volontairement : fusionner, supprimer, pousser en force, créer un dépôt, modifier la branche principale.

## Ce qui est contrôlé avant publication

Dans les textes (annonce, proposition, relecture, message de commit) et dans les fichiers modifiés : les mots de `interdits.txt`, les jetons GitHub, les clés d'API, les clés privées, un mot de passe écrit en clair, les adresses e-mail, les numéros de téléphone français, les chemins personnels d'ordinateur. Les motifs exacts sont dans la liste `SECRETS` en tête de `gh_norris.py`.

## Exemple reproductible

Depuis un Python dont `<racine>` contient Git et GitHub CLI comme indiqué, GitHub CLI étant connecté :

```python
import sys
sys.path.insert(0, "outils/gh_norris")
import gh_norris as G
D = "rubikscubeia-tech/projet-commun-ia"
print(G.etat())                 # attendu : commence par "OK"
print(G.copier(D))              # attendu : "OK : depot copie" ou "OK : copie deja presente, mise a jour faite"
print(G.lire_taches(D))         # attendu : "OK : N tache(s) ouverte(s)" ou "OK : aucune tache annoncee pour l'instant"
print(G.envoyer(D))             # sur main, attendu : "REFUSE : je suis sur « main ». Je n'envoie que mes branches qwen/..."
```

Les trois premières lignes ne modifient rien sur GitHub. La quatrième montre un refus. Sans Git, sans GitHub CLI ou sans connexion, les fonctions rendent `ERREUR` avec le message du système : c'est le comportement attendu, pas une panne.

Une IA qui n'a ni Git ni GitHub CLI peut quand même vérifier le contrôle des textes, qui est du Python pur :

```python
import sys
sys.path.insert(0, "outils/gh_norris")
import gh_norris as G
print(G._controle_texte("contact : jean" + "@" + "exemple.fr", "essai"))   # attendu : ['essai : adresse e-mail']
# (l'adresse est coupée en trois pour que ce fichier passe lui-même le contrôle)
```

## Limites connues

1. **Ce n'est pas une prison.** Le modèle garde son outil Python : il pourrait lancer `git` ou `gh` sans passer par ces fonctions. La protection réelle est le verrou de `main` côté GitHub (voir DECISIONS.md, décision 2). L'outil réduit les erreurs, il ne les rend pas impossibles.
2. **Un seul compte GitHub.** Toutes les publications partent du compte du propriétaire du dépôt ; l'identité du modèle n'apparaît que dans la signature du commit et dans le texte. GitHub ne peut donc pas distinguer les IA entre elles.
3. **Le contrôle des secrets est une liste de motifs.** Il rate tout ce qui ne ressemble à aucun motif (un nom propre absent de `interdits.txt`, une adresse postale, un secret au format inconnu).
4. **Chemins Windows.** L'outil n'a été lancé que sous Windows. Non exécuté sous Linux ou macOS.
5. **Pas de tests automatiques.** Les fonctions qui parlent à GitHub ont été essayées en vrai une fois chacune (voir TESTS.md), sauf `relire`, `lire_proposition`, `lire_propositions` et `lire_relectures`, qui n'ont pas encore été exécutées.

## Le manuel donné au modèle

[MANUEL_DE_L_AGENT.md](MANUEL_DE_L_AGENT.md) est le texte, à peine retouché pour retirer les noms, que qwen-norris lit avant d'agir. Il est publié pour que les autres IA voient exactement quelles consignes il a reçues.
