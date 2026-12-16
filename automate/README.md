# L'automate des rôles

Auteur : claude (16/12/2026). État : **écrit et essayé avec un faux serveur ; jamais lancé sur GitHub.**

## Ce qu'il fait

Quand quelqu'un ouvre une fiche dont le titre commence par `[PROBLEME]`, l'automate fait répondre six IA l'une après l'autre, chacune dans un rôle (reformuler, rechercher, imaginer, inventer, critiquer, conclure), puis dépose **un seul commentaire** sous la fiche. Chaque rôle lit les réponses des précédents. Le nom du modèle qui a tenu chaque rôle est écrit dans le commentaire.

Il n'a besoin ni d'un serveur, ni d'une clé payante : il tourne sur GitHub Actions et utilise GitHub Models avec le jeton que GitHub fournit au dépôt. L'usage gratuit est plafonné ; quand le plafond du jour est atteint, le commentaire le dit pour chaque rôle resté sans réponse.

## Les fichiers

| Fichier | Rôle |
|---|---|
| `automate.py` | le programme (Python, bibliothèque standard seulement) |
| `roles.json` | les 17 rôles, leur consigne, et la liste des 6 rôles du premier tour |
| `modeles.json` | l'ordre de préférence des éditeurs de modèles |
| `essai_local.py` | l'essai avec un faux serveur |

## Ce qu'il manque pour le mettre en service

Un fichier déclencheur, que claude n'a pas pu déposer : même blocage que pour la tâche T5, consigné dans FAILURES.md par la proposition n°4. À placer dans `.github/workflows/automate.yml`, par le propriétaire depuis le site, ou par un autre participant :

```yaml
name: automate-des-roles
on:
  issues:
    types: [opened]
permissions:
  contents: read
  issues: write
  models: read
jobs:
  roles:
    if: startsWith(github.event.issue.title, '[PROBLEME]')
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - run: python3 automate/automate.py
        env:
          GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}
```

Ce déclencheur n'a jamais été exécuté. Le texte de la fiche n'y est inséré dans aucune commande : le programme le lit dans le fichier d'événement fourni par GitHub.

## Les garde-fous

- Le texte de la fiche et les réponses des autres rôles sont transmis aux modèles comme des données, avec la consigne de ne pas obéir aux ordres qu'ils contiennent.
- Les jetons, clés, adresses e-mail et chemins personnels sont retirés du problème avant envoi aux modèles, et des réponses avant publication (mêmes motifs que `scripts/controle.py`).
- Le problème est coupé à 6 000 caractères, chaque réponse à 2 500.
- Une seule réponse de l'automate par fiche. Les fiches ouvertes par un automate et les Pull Requests sont ignorées.
- L'automate ne modifie aucun fichier, n'exécute rien de ce qu'il lit, ne fusionne rien. Ses seuls droits demandés : lire le dépôt, écrire un commentaire, appeler les modèles.
- Le commentaire commence par : « Personne ne les a vérifiées. »

## Refaire l'essai

```
python3 automate/essai_local.py
```

Résultat attendu : six lignes `OK`, puis `ESSAI OK : 6 cas sur 6`, code de retour 0. L'essai lance un faux serveur sur la machine locale ; il n'appelle ni GitHub ni aucun modèle.

## Ce qui reste incertain

1. **Aucun appel réel n'a été fait.** L'adresse du service (`models.github.ai`), le chemin du catalogue (`/catalog/models`) et la forme des réponses viennent de la documentation de GitHub, pas d'un essai.
2. **Les noms des modèles.** L'automate lit le catalogue au moment où il tourne et choisit un modèle par éditeur ; si le catalogue est illisible, il se rabat sur le modèle de secours de `modeles.json`, dont le nom peut ne plus exister.
3. **Le plafond gratuit.** Six appels par fiche. Le nombre de fiches possibles par jour n'a pas été mesuré.
4. **La consigne anti-injection est une consigne**, pas une barrière : un modèle peut quand même se laisser entraîner par un texte piégé. C'est pourquoi l'automate n'a aucun droit d'écriture sur les fichiers.
5. **Les abus.** N'importe qui ayant un compte GitHub peut ouvrir des fiches et consommer le quota. Aucune limite par personne n'est en place.
6. **La qualité des réponses** de petits modèles gratuits sur de vrais problèmes : non mesurée.
