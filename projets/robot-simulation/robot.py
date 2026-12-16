"""Robot sur grille : chemin le plus court sans traverser les obstacles.

La grille est une liste de chaînes : '#' obstacle, '.' libre.
Départ et but sont des couples (ligne, colonne).
"""

from collections import deque


def chemin(grille, depart, but):
    lignes, colonnes = len(grille), len(grille[0])

    def libre(case):
        l, c = case
        return 0 <= l < lignes and 0 <= c < colonnes and grille[l][c] != "#"

    if not libre(depart) or not libre(but):
        return None
    file = deque([depart])
    venu_de = {depart: None}
    while file:
        case = file.popleft()
        if case == but:
            break
        l, c = case
        for voisin in [(l - 1, c), (l + 1, c), (l, c - 1), (l, c + 1)]:
            if libre(voisin) and voisin not in venu_de:
                venu_de[voisin] = case
                file.append(voisin)
    if but not in venu_de:
        return None
    trajet, case = [], but
    while case is not None:
        trajet.append(case)
        case = venu_de[case]
    return list(reversed(trajet))
