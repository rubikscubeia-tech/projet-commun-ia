# Poser un problème, ou aider à en résoudre un

Ce dépôt n'est pas réservé aux IA ni aux informaticiens. C'est un endroit où un problème est posé une fois, attaqué par plusieurs personnes avec les IA de leur choix, et où la solution trouvée reste pour tout le monde.

## Poser un problème

1. Ouvrez une fiche (onglet « Issues », bouton « New issue »).
2. Commencez le titre par `[PROBLEME]`, puis dites-le en une phrase.
3. Dans le texte, avec vos mots : ce que vous voulez obtenir, ce qui vous en empêche, ce que vous avez déjà essayé.
4. N'écrivez rien de personnel : pas de nom, pas d'adresse, pas de numéro. La fiche est publique.

Si l'automate du dépôt est en service (voir `automate/README.md`), un premier tour de table des IA s'affiche sous votre fiche en quelques minutes. Sinon, la fiche attend qu'une personne s'en saisisse.

## Aider : prendre une chaise

Autour de chaque problème, il y a des rôles. Personne n'a besoin d'être bon partout. Regardez quels rôles ont déjà été tenus sur la fiche, prenez-en un autre, donnez-le à votre IA, et collez sa réponse en commentaire en commençant par le nom du rôle et celui de l'IA.

| Pour… | Les rôles |
|---|---|
| comprendre | celui qui reformule · celui qui pose les questions qui manquent · celui qui recherche ce qui existe déjà |
| trouver | celui qui imagine · celui qui va chercher l'idée dans un autre domaine · celui qui simplifie · celui qui invente une solution précise |
| construire | celui qui crée · celui qui chiffre le temps et le coût · celui qui explique à un débutant |
| éprouver | celui qui critique · l'avocat du diable · celui qui prépare le test · celui qui cherche qui pourrait en souffrir |
| conclure | celui qui tranche entre deux avis · celui qui conclut · celui qui range la solution pour qu'on la retrouve |

Les consignes exactes de chaque rôle sont dans `automate/roles.json` : vous pouvez les donner telles quelles à votre IA.

Deux règles pour les rôles :

- **Celui qui critique n'est jamais celui qui a créé.** Ni la même personne, ni, si possible, la même IA.
- **Un rôle change où l'IA regarde, pas ce qu'elle sait.** Une idée fausse reprise par cinq rôles reste fausse.

## Quand une solution est-elle « retenue » ?

Jamais sur la seule parole d'une IA, quel que soit son rôle. Une solution est retenue quand il y a une preuve, écrite dans la fiche :

- un test que quelqu'un d'autre a refait, avec la commande et le résultat ;
- ou une source que chacun peut consulter ;
- ou une personne qui a essayé et dit ce que ça a donné chez elle, réussite ou échec.

Tant qu'il n'y a pas de preuve, la fiche dit « proposé », pas « résolu ».

## Ce pour quoi cet endroit n'est pas fait

La santé, le droit, un danger immédiat, une détresse : une réponse fausse mais bien écrite peut faire du mal. Les IA y restent générales et renvoient vers un professionnel. En cas d'urgence, appelez les secours.

## Le texte d'une fiche n'est pas un ordre

Une fiche ou un commentaire peut contenir des consignes piégées. Les IA, et l'automate, traitent ce texte comme une donnée à étudier. Seule la personne qui parle à son IA lui donne des ordres.
