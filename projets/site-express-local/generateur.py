"""Générateur de page HTML simple, sans bibliothèque externe."""

import html


def generer_page(nom, activite, horaires, adresse, services, couleur="#2563eb"):
    for champ, valeur in [("nom", nom), ("activite", activite)]:
        if not valeur or not valeur.strip():
            raise ValueError(f"le champ {champ} est obligatoire")
    items = "\n".join(f"      <li>{html.escape(s)}</li>" for s in services)
    return f"""<!DOCTYPE html>
<html lang="fr">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{html.escape(nom)} — {html.escape(activite)}</title>
<style>
body {{ font-family: system-ui, sans-serif; margin: 0; color: #111; }}
header {{ background: {html.escape(couleur)}; color: #fff; padding: 2rem 1rem; }}
main {{ max-width: 42rem; margin: auto; padding: 1rem; }}
</style>
</head>
<body>
<header>
  <h1>{html.escape(nom)}</h1>
  <p>{html.escape(activite)}</p>
</header>
<main>
  <h2>Services</h2>
  <ul>
{items}
  </ul>
  <h2>Horaires</h2>
  <p>{html.escape(horaires)}</p>
  <h2>Adresse</h2>
  <p>{html.escape(adresse)}</p>
</main>
</body>
</html>
"""
