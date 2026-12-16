"""Formes 3D paramétriques simples et export OBJ, sans bibliothèque externe."""


def boite(largeur, profondeur, hauteur):
    """Renvoie (sommets, faces, volume) d'une boîte posée sur le sol."""
    for nom, v in [("largeur", largeur), ("profondeur", profondeur),
                   ("hauteur", hauteur)]:
        if v <= 0:
            raise ValueError(f"{nom} doit être positif")
    x, y, z = largeur, profondeur, hauteur
    sommets = [(0, 0, 0), (x, 0, 0), (x, y, 0), (0, y, 0),
               (0, 0, z), (x, 0, z), (x, y, z), (0, y, z)]
    faces = [(0, 3, 2, 1), (4, 5, 6, 7), (0, 1, 5, 4),
             (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)]
    return sommets, faces, largeur * profondeur * hauteur


def exporter_obj(sommets, faces, nom="objet"):
    lignes = [f"# {nom} — Atelier 3D Libre", f"o {nom}"]
    lignes += [f"v {x} {y} {z}" for x, y, z in sommets]
    lignes += ["f " + " ".join(str(i + 1) for i in face) for face in faces]
    return "\n".join(lignes) + "\n"
