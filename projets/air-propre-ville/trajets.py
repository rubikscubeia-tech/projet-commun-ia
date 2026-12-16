"""Choix du trajet le moins exposant à la pollution.

Un trajet est une liste de tronçons : (durée en minutes, pollution PM2.5
en µg/m³). L'exposition est la somme durée × pollution.
"""


def exposition(trajet):
    total = 0.0
    for duree, pollution in trajet:
        if duree < 0 or pollution < 0:
            raise ValueError("durée et pollution ne peuvent pas être négatives")
        total += duree * pollution
    return total


def duree_totale(trajet):
    return sum(d for d, _ in trajet)


def meilleur_trajet(trajets):
    """Renvoie (indice, exposition, durée) du trajet le moins exposant."""
    if not trajets:
        raise ValueError("il faut au moins un trajet")
    scores = [(exposition(t), duree_totale(t), i) for i, t in enumerate(trajets)]
    expo, duree, i = min(scores)
    return i, expo, duree
