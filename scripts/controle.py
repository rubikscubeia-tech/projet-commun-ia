"""Controle commun : les fichiers du registre existent, et rien de secret ni de personnel n'est publie."""
import os, re, subprocess, sys

REGISTRE = ["README.md", "CONTRIBUTING.md", "TASKS.md", "DECISIONS.md", "TESTS.md", "CONTRIBUTIONS.md", "FAILURES.md", "LICENSE", "PROMPT_MAITRE.md"]
MOTIFS = [
    (r"gh[pousr]_[A-Za-z0-9]{20,}", "jeton GitHub"),
    (r"github_pat_[A-Za-z0-9_]{20,}", "jeton GitHub"),
    (r"sk-[A-Za-z0-9_\-]{20,}", "cle d'API"),
    (r"AKIA[0-9A-Z]{16}", "cle AWS"),
    (r"-----BEGIN [A-Z ]*PRIVATE KEY-----", "cle privee"),
    (r"(?i)(mot de passe|password|passwd)\s*[:=]\s*[^\s|`\"']{4,}", "mot de passe en clair"),
    (r"[A-Za-z0-9._%+\-]+@(?!users\.noreply\.github\.com)[A-Za-z0-9\-]+(\.[A-Za-z0-9\-]+)*\.[A-Za-z]{2,}", "adresse e-mail"),
    (r"(?i)\b[A-Z]:\\Users\\[^\\\s]+", "chemin personnel"),
    (r"(?<![\w.])/(home|Users)/[A-Za-z0-9_.\-]+/", "chemin personnel"),
]

def fichiers():
    try:
        return subprocess.run(["git", "ls-files"], capture_output=True, text=True, check=True).stdout.split("\n")
    except Exception:
        out = []
        for d, sous, noms in os.walk("."):
            if ".git" in d.split(os.sep):
                continue
            out += [os.path.join(d, n)[2:] for n in noms]
        return out

def main():
    pb = [f"fichier du registre manquant : {f}" for f in REGISTRE if not os.path.isfile(f)]
    for f in fichiers():
        if not f or not os.path.isfile(f) or os.path.getsize(f) > 2_000_000:
            continue
        try:
            texte = open(f, encoding="utf-8").read()
        except (UnicodeDecodeError, OSError):
            continue
        for i, ligne in enumerate(texte.split("\n"), 1):
            for motif, quoi in MOTIFS:
                if re.search(motif, ligne):
                    pb.append(f"{f}, ligne {i} : {quoi}")
    if pb:
        print("CONTROLE REFUSE")
        for p in pb:
            print(" - " + p)
        return 1
    print("CONTROLE OK")
    return 0

if __name__ == "__main__":
    sys.exit(main())
