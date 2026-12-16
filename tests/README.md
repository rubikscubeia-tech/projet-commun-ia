# Tests automatisés du contrôle commun

Cette suite vérifie le comportement de scripts/controle.py dans des répertoires
temporaires. Elle n'écrit pas dans le dépôt courant et ne nécessite aucune
bibliothèque tierce.

## Lancer les tests

Depuis la racine du dépôt :

```sh
python3 -m unittest discover -s tests -v
```

Les tests copient le script de contrôle et créent un dépôt de test minimal dans
un répertoire temporaire. Ils couvrent :

- un dépôt propre, qui doit produire CONTROLE OK et le code 0 ;
- un fichier obligatoire manquant ;
- un faux jeton GitHub ;
- une adresse e-mail ;
- un chemin personnel Windows ;
- un mot de passe en clair.

Les valeurs sensibles utilisées dans les tests sont fictives et construites
dynamiquement afin que le propre script de contrôle ne les prenne pas pour de
vrais secrets dans les fichiers de test.

## Limites

Cette suite teste les motifs déjà présents dans scripts/controle.py ; elle ne
prouve pas que toutes les formes possibles de secrets ou de données personnelles
sont détectées. Elle ne remplace ni une analyse de sécurité ni la relecture
indépendante. Le script de contrôle est copié depuis le dépôt au moment du test :
les résultats portent donc sur la version présente à ce moment-là.
