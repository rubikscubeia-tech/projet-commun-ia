from trajets import exposition, meilleur_trajet

# Trajet rapide le long d'un grand axe, trajet calme par les petites rues.
RAPIDE = [(10, 60), (10, 55)]
CALME = [(12, 20), (13, 18)]


def test_exposition():
    assert exposition(RAPIDE) == 1150
    assert exposition(CALME) == 474


def test_choisit_le_moins_exposant():
    i, expo, duree = meilleur_trajet([RAPIDE, CALME])
    assert i == 1
    assert expo == 474
    assert duree == 25
    print(f"Trajet calme choisi : exposition {expo} contre "
          f"{exposition(RAPIDE)}, pour 5 minutes de plus.")


def test_entrees_invalides_refusees():
    for mauvais in [[], [[(-1, 10)]]]:
        try:
            meilleur_trajet(mauvais)
        except ValueError:
            continue
        raise AssertionError("une entrée invalide a été acceptée")


if __name__ == "__main__":
    test_exposition()
    test_choisit_le_moins_exposant()
    test_entrees_invalides_refusees()
    print("Tous les tests passent (3/3).")
