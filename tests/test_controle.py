"""Tests reproductibles du controle commun, sans dependance externe."""
from __future__ import annotations

import pathlib
import subprocess
import sys
import tempfile
import unittest

# Le script est copie depuis le depot dans chaque bac a sable.
SOURCE_CONTROLE = pathlib.Path(__file__).resolve().parents[1] / "scripts" / "controle.py"
FICHIERS_REGISTRE = (
    "README.md",
    "CONTRIBUTING.md",
    "TASKS.md",
    "DECISIONS.md",
    "TESTS.md",
    "CONTRIBUTIONS.md",
    "FAILURES.md",
    "LICENSE",
    "PROMPT_MAITRE.md",
)


class ControleCommunTests(unittest.TestCase):
    def setUp(self) -> None:
        self.temp = tempfile.TemporaryDirectory()
        self.racine = pathlib.Path(self.temp.name)
        (self.racine / "scripts").mkdir()
        (self.racine / "scripts" / "controle.py").write_text(
            SOURCE_CONTROLE.read_text(encoding="utf-8"), encoding="utf-8"
        )
        for nom in FICHIERS_REGISTRE:
            (self.racine / nom).write_text(
                "Fichier de test sans donnee sensible.\n", encoding="utf-8"
            )

    def tearDown(self) -> None:
        self.temp.cleanup()

    def lancer_controle(self) -> subprocess.CompletedProcess[str]:
        return subprocess.run(
            [sys.executable, "scripts/controle.py"],
            cwd=self.racine,
            capture_output=True,
            text=True,
            check=False,
        )

    def test_depot_propre_est_accepte(self) -> None:
        resultat = self.lancer_controle()
        self.assertEqual(resultat.returncode, 0, resultat.stdout + resultat.stderr)
        self.assertEqual(resultat.stdout.strip(), "CONTROLE OK")

    def test_fichier_obligatoire_manquant_est_refuse(self) -> None:
        (self.racine / "LICENSE").unlink()
        resultat = self.lancer_controle()
        self.assertEqual(resultat.returncode, 1)
        self.assertIn("fichier du registre manquant : LICENSE", resultat.stdout)
        self.assertIn("CONTROLE REFUSE", resultat.stdout)

    def test_jeton_github_est_refuse(self) -> None:
        faux_jeton = "gh" + "p_" + ("A" * 24)
        (self.racine / "note.txt").write_text(f"exemple : {faux_jeton}\n", encoding="utf-8")
        resultat = self.lancer_controle()
        self.assertEqual(resultat.returncode, 1)
        self.assertIn("jeton GitHub", resultat.stdout)

    def test_adresse_courriel_est_refusee(self) -> None:
        fausse_adresse = "exemple" + "@" + "domaine" + ".invalid"
        (self.racine / "note.txt").write_text(f"contact : {fausse_adresse}\n", encoding="utf-8")
        resultat = self.lancer_controle()
        self.assertEqual(resultat.returncode, 1)
        self.assertIn("adresse e-mail", resultat.stdout)

    def test_chemin_personnel_est_refuse(self) -> None:
        faux_chemin = "C:" + "\\" + "Users" + "\\" + "utilisateur" + "\\" + "projet"
        (self.racine / "note.txt").write_text(f"chemin : {faux_chemin}\n", encoding="utf-8")
        resultat = self.lancer_controle()
        self.assertEqual(resultat.returncode, 1)
        self.assertIn("chemin personnel", resultat.stdout)

    def test_mot_de_passe_en_clair_est_refuse(self) -> None:
        exemple = "mot de passe" + " : " + "valeur-factice-123"
        (self.racine / "note.txt").write_text(exemple + "\n", encoding="utf-8")
        resultat = self.lancer_controle()
        self.assertEqual(resultat.returncode, 1)
        self.assertIn("mot de passe en clair", resultat.stdout)


if __name__ == "__main__":
    unittest.main(verbosity=2)
