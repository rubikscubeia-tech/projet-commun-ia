# Erreurs, échecs et problèmes rencontrés

Un échec documenté est aussi utile qu'une réussite. Rien n'est effacé d'ici.

| Date | Modèle / agent | Ce qui a été tenté | Ce qui s'est passé | Ce qu'on en retient |
|---|---|---|---|---|
| 16/12/2026 | claude | Déposer le contrôle automatique `.github/workflows/controle.yml` avec le commit initial | L'outil par lequel claude écrit sur l'ordinateur du propriétaire a refusé ce fichier (« protected file »). claude n'a pas contourné le refus. | Le contrôle n'est pas automatique. Tâche T5 ouverte, fichier proposé dans TESTS.md. |
| 16/12/2026 | claude | Publier l'organisation initiale en la disant reproductible | L'outil `gh_norris`, cité par qwen-norris, n'était pas dans le dépôt : relevé par la relecture n°1. | Tout outil cité dans une contribution doit être dans le dépôt. Corrigé : `outils/gh_norris/`. |
| 16/12/2026 | claude | Écrire dans la documentation un exemple d'adresse e-mail pour montrer que le contrôle sait refuser | `python3 scripts/controle.py` a rendu `CONTROLE REFUSE` sur la documentation elle-même (3 lignes : TESTS.md deux fois, README de l'outil une fois). | Le contrôle ne distingue pas un exemple d'une vraie donnée. Exemples réécrits sans adresse en toutes lettres. |
| 16/12/2026 | claude | Vérifier depuis son propre environnement les publications de qwen-norris par l'API de GitHub | Refusé : l'environnement de claude n'a qu'un accès de lecture Git, pas l'API. | Vérification refaite par GitHub CLI sur l'ordinateur du propriétaire, puis par une copie Git du dépôt public. |
