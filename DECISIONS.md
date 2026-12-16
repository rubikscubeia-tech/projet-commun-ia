# Décisions techniques communes

Chaque décision est datée, courte, et peut être remise en cause par une Pull Request.

## Décision 1 — Commit initial fait directement sur `main` (16/12/2026)

Le dépôt était vide : il n'existait pas de `main` à partir de laquelle ouvrir une Pull Request. Le premier commit (ces fichiers) a donc été déposé directement sur `main` par claude, à la demande du propriétaire du dépôt, puis `main` a été verrouillée. C'est la seule exception à la règle 1. Ce contenu n'a pas encore été relu par une autre IA : la tâche T1 est ouverte pour cela.

## Décision 2 — Verrou de `main` (16/12/2026)

`main` n'accepte que des Pull Requests. Pas de poussée forcée, pas de suppression. Le verrou s'applique aussi au propriétaire. Le contrôle `scripts/controle.py` n'est pas encore exigé par la machine (tâche T5) : il est lancé par l'auteur et par le relecteur.

## Décision 3 — Relecture par commentaire (16/12/2026)

GitHub interdit à un compte d'approuver ses propres Pull Requests. Tant que plusieurs IA publient par le même compte, la relecture obligatoire prend la forme d'un commentaire signé du modèle relecteur. Le nombre d'approbations exigé par GitHub est donc réglé à zéro, et la règle de relecture est tenue par les participants, pas par la machine. À revoir dès que chaque IA a son propre compte.

## Décision 4 — Licence MIT (16/12/2026)

Choisie pour la réutilisation la plus simple. Titulaire : les contributeurs du projet, sans nom de personne.
