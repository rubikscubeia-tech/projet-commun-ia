from robot import chemin

ENTREPOT = [
    ".....",
    ".###.",
    ".....",
    ".###.",
    ".....",
]


def test_chemin_sans_collision():
    trajet = chemin(ENTREPOT, (0, 0), (4, 4))
    assert trajet is not None
    assert trajet[0] == (0, 0) and trajet[-1] == (4, 4)
    for l, c in trajet:
        assert ENTREPOT[l][c] != "#"
    for (l1, c1), (l2, c2) in zip(trajet, trajet[1:]):
        assert abs(l1 - l2) + abs(c1 - c2) == 1
    print(f"Entrepôt traversé en {len(trajet) - 1} pas, sans collision.")


def test_but_inaccessible_dit_franchement():
    grille = ["...", "###", "..."]
    assert chemin(grille, (0, 0), (2, 2)) is None


def test_depart_dans_un_mur_refuse():
    assert chemin(ENTREPOT, (1, 1), (4, 4)) is None


if __name__ == "__main__":
    test_chemin_sans_collision()
    test_but_inaccessible_dit_franchement()
    test_depart_dans_un_mur_refuse()
    print("Tous les tests passent (3/3).")
