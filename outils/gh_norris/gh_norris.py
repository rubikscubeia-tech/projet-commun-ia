"""GitHub pour Norris (Qwen) : les seules actions permises sur le depot commun des IA, avec des garde-fous.
Chaque fonction rend un TEXTE court qui commence par OK, REFUSE ou ERREUR. Rien n'est jamais suppose : ce qui est rendu est ce que GitHub ou Git a vraiment repondu.
Regles du projet commun : une branche par IA (qwen/...), jamais main, annoncer sa tache avant, proposer par Pull Request, aucun nom ni secret publie.
Ecrit le 16/12/2026 par claude pour l'agent qwen-norris. Ne fusionne rien, ne supprime rien, ne cree aucun depot.
Documentation : README.md du meme dossier."""
import os, re, json, subprocess

RACINE = os.environ.get("NORRIS_RACINE") or os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
ICI = os.path.dirname(os.path.abspath(__file__))
GIT = os.path.join(RACINE, "outils", "git", "cmd", "git.exe")
GH = os.path.join(RACINE, "outils", "gh", "bin", "gh.exe")
DEPOTS = os.path.join(ICI, "depots")
MOI = "qwen"
SIGNATURE = ("qwen-norris", "qwen-norris@users.noreply.github.com")
SECRETS = [(r"gh[pousr]_[A-Za-z0-9]{20,}", "jeton GitHub"), (r"github_pat_[A-Za-z0-9_]{20,}", "jeton GitHub"), (r"sk-[A-Za-z0-9_\-]{20,}", "cle d'API"),
           (r"AKIA[0-9A-Z]{16}", "cle AWS"), (r"-----BEGIN [A-Z ]*PRIVATE KEY-----", "cle privee"), (r"(?i)(mot de passe|password|passwd)\s*[:=]\s*\S+", "mot de passe"),
           (r"[A-Za-z0-9._%+\-]+@(?!users\.noreply\.github\.com)[A-Za-z0-9.\-]+\.[A-Za-z]{2,}", "adresse e-mail"), (r"(?<!\d)0[1-9](?:[ .]?\d{2}){4}(?!\d)", "numero de telephone"),
           (r"(?i)[A-Z]:\\Users\\", "chemin personnel du PC"), (r"(?i)/(home|Users)/[a-z0-9_.\-]+/", "chemin personnel")]

def _interdits():
    try: return [l.strip().lower() for l in open(os.path.join(ICI, "interdits.txt"), encoding="utf-8") if l.strip() and not l.startswith("#")]
    except OSError: return []

def _lancer(cmd, dossier=None, delai=180):
    env = dict(os.environ); env["GH_PROMPT_DISABLED"] = "1"; env["GIT_TERMINAL_PROMPT"] = "0"; env["GH_NO_UPDATE_NOTIFIER"] = "1"; env["NO_COLOR"] = "1"
    env["PATH"] = os.path.dirname(GIT) + os.pathsep + os.path.dirname(GH) + os.pathsep + env.get("PATH", "")
    try:
        r = subprocess.run(cmd, cwd=dossier, env=env, capture_output=True, timeout=delai)
        return r.returncode, (r.stdout.decode("utf-8", "replace") + r.stderr.decode("utf-8", "replace")).strip()
    except subprocess.TimeoutExpired: return 1, f"pas de reponse en {delai} s"
    except OSError as e: return 1, str(e)

def _git(dossier, *args, delai=180):
    aide = '!"' + GH.replace("\\", "/") + '" auth git-credential'
    return _lancer([GIT, "-c", "credential.helper=", "-c", "credential.helper=" + aide, "-c", "core.longpaths=true"] + list(args), dossier, delai)

def _gh(*args, dossier=None): return _lancer([GH] + list(args), dossier)

def _nom(depot):
    if not re.fullmatch(r"[A-Za-z0-9_.\-]+/[A-Za-z0-9_.\-]+", depot or ""): return None
    return depot.split("/")[1]

def _controle_texte(texte, ou):
    """Rend la liste des problemes (nom interdit, secret, donnee personnelle) trouves dans un texte."""
    pb = []; bas = (texte or "").lower()
    for mot in _interdits():
        if mot in bas: pb.append(f"{ou} : mot interdit « {mot} »")
    for motif, quoi in SECRETS:
        if re.search(motif, texte or ""): pb.append(f"{ou} : {quoi}")
    return pb

def _branche(d):
    c, s = _git(d, "rev-parse", "--abbrev-ref", "HEAD"); return s.strip() if c == 0 else ""

def _principale(d):
    c, s = _git(d, "symbolic-ref", "--short", "refs/remotes/origin/HEAD")
    return s.strip().split("/", 1)[1] if c == 0 and "/" in s else "main"

def dossier(depot):
    """Le dossier du PC ou se trouve la copie du depot (c'est la qu'on ecrit les fichiers)."""
    n = _nom(depot); return os.path.join(DEPOTS, n) if n else ""

def depot_commun():
    """Le depot commun des IA (ecrit dans depot.txt par la personne qui installe l'outil). Rend "proprietaire/nom", ou "" s'il n'est pas encore choisi."""
    try: return open(os.path.join(ICI, "depot.txt"), encoding="utf-8").read().strip()
    except OSError: return ""

def etat():
    """Suis-je connecte ? Avec quel compte ? Quels droits ?"""
    c, s = _gh("auth", "status")
    s = re.sub(r"gh[pousr]_\S+", "(jeton cache)", s)
    c2, v = _lancer([GIT, "--version"]); c3, w = _gh("--version")
    return ("OK" if c == 0 else "ERREUR") + " : " + s + "\n" + v + "\n" + w.splitlines()[0]

def depots():
    """Les depots du compte connecte."""
    c, s = _gh("repo", "list", "--limit", "50", "--json", "nameWithOwner,visibility,description")
    if c != 0: return "ERREUR : " + s
    L = json.loads(s or "[]")
    return "OK : " + (str(len(L)) + " depot(s)\n" + "\n".join(f"- {x['nameWithOwner']} ({x['visibility'].lower()}) {x.get('description') or ''}" for x in L) if L else "aucun depot sur ce compte")

def copier(depot):
    """Copie le depot sur le PC (ou le met a jour s'il y est deja). A faire avant tout travail."""
    n = _nom(depot)
    if not n: return "REFUSE : le depot s'ecrit proprietaire/nom"
    d = dossier(depot); os.makedirs(DEPOTS, exist_ok=True)
    if os.path.isdir(os.path.join(d, ".git")):
        c, s = _git(d, "fetch", "--prune", "origin")
        return ("OK : copie deja presente, mise a jour faite" if c == 0 else "ERREUR : " + s) + f"\ndossier : {d}\nbranche actuelle : {_branche(d)}"
    c, s = _git(DEPOTS, "clone", f"https://github.com/{depot}.git", n, delai=600)
    if c != 0: return "ERREUR : " + s
    _git(d, "config", "user.name", SIGNATURE[0]); _git(d, "config", "user.email", SIGNATURE[1])
    return f"OK : depot copie\ndossier : {d}\nbranche actuelle : {_branche(d)}"

def lire_taches(depot):
    """Les taches deja annoncees (Issues ouvertes). A lire AVANT d'en prendre une."""
    c, s = _gh("issue", "list", "-R", depot, "--state", "open", "--limit", "50", "--json", "number,title,author,body")
    if c != 0: return "ERREUR : " + s
    L = json.loads(s or "[]")
    if not L: return "OK : aucune tache annoncee pour l'instant"
    return "OK : " + str(len(L)) + " tache(s) ouverte(s)\n" + "\n".join(f"- n°{x['number']} : {x['title']}\n    {(x.get('body') or '').strip()[:300]}" for x in L)

def annoncer_tache(depot, titre, texte):
    """Annonce ma tache (Issue) AVANT de commencer : identite du modele, tache, resultat vise, fichiers prevus, dependances."""
    pb = _controle_texte(titre + "\n" + texte, "annonce")
    if pb: return "REFUSE : " + " ; ".join(pb) + ". Retire-le et recommence."
    if len(texte.strip()) < 80: return "REFUSE : l'annonce doit dire qui tu es (modele), la tache, le resultat vise, les fichiers prevus et les dependances."
    c, s = _gh("issue", "create", "-R", depot, "--title", titre, "--body", texte)
    return ("OK : tache annoncee " + s.splitlines()[-1]) if c == 0 else "ERREUR : " + s

def nouvelle_branche(depot, tache):
    """Cree MA branche qwen/<tache> a partir de la branche principale a jour, et s'y place."""
    d = dossier(depot)
    if not os.path.isdir(os.path.join(d, ".git")): return "REFUSE : copie d'abord le depot avec copier(depot)"
    court = re.sub(r"[^a-z0-9]+", "-", tache.lower()).strip("-")[:50]
    if not court: return "REFUSE : donne un nom de tache en lettres simples"
    nom = f"{MOI}/{court}"; p = _principale(d); _git(d, "fetch", "origin")
    c, s = _git(d, "switch", "-c", nom, f"origin/{p}")
    if c != 0:
        c, s = _git(d, "switch", nom)
    return (f"OK : je suis sur la branche {nom}\ndossier ou ecrire : {d}") if c == 0 else "ERREUR : " + s

def controler(depot):
    """Cherche dans les fichiers modifies tout ce qui ne doit pas etre publie (noms, chemins du PC, cles, e-mails, telephones)."""
    d = dossier(depot); c, s = _git(d, "status", "--porcelain", "-uall")
    if c != 0: return ["git : " + s], []
    fichiers = [l[3:].strip().strip('"').split(" -> ")[-1] for l in s.splitlines() if l.strip()]; pb = []
    for f in fichiers:
        pb += _controle_texte(f, f"nom du fichier {f}"); ch = os.path.join(d, f)
        if not os.path.isfile(ch): continue
        if os.path.getsize(ch) > 2_000_000: pb.append(f"{f} : fichier de plus de 2 Mo"); continue
        try: pb += _controle_texte(open(ch, encoding="utf-8", errors="replace").read(), f)
        except OSError as e: pb.append(f"{f} : illisible ({e})")
    return pb, fichiers

def enregistrer(depot, message):
    """Enregistre mes modifications sur MA branche (commit). Refuse sur la branche principale et s'il reste un nom ou un secret."""
    d = dossier(depot); b = _branche(d)
    if not b.startswith(MOI + "/"): return f"REFUSE : je suis sur « {b} ». Je n'enregistre que sur une branche {MOI}/... : fais nouvelle_branche(depot, tache)."
    pb, fichiers = controler(depot)
    if not fichiers: return "REFUSE : aucun fichier modifie, rien a enregistrer"
    pb += _controle_texte(message, "message")
    if pb: return "REFUSE : a corriger avant d'enregistrer :\n- " + "\n- ".join(sorted(set(pb))[:20])
    _git(d, "config", "user.name", SIGNATURE[0]); _git(d, "config", "user.email", SIGNATURE[1])
    c, s = _git(d, "add", "-A")
    if c == 0: c, s = _git(d, "commit", "-m", message)
    return (f"OK : enregistre sur {b} ({len(fichiers)} fichier(s)) : " + ", ".join(fichiers[:15])) if c == 0 else "ERREUR : " + s

def envoyer(depot):
    """Envoie MA branche sur GitHub. Refuse la branche principale."""
    d = dossier(depot); b = _branche(d)
    if not b.startswith(MOI + "/"): return f"REFUSE : je suis sur « {b} ». Je n'envoie que mes branches {MOI}/..."
    c, s = _git(d, "push", "-u", "origin", b)
    return (f"OK : branche {b} envoyee sur GitHub") if c == 0 else "ERREUR : " + s

def proposer(depot, titre, texte):
    """Ouvre la Pull Request de MA branche vers la branche principale. Le texte doit dire : objectif, fichiers, tests REELLEMENT faits et leurs resultats, limites."""
    d = dossier(depot); b = _branche(d)
    if not b.startswith(MOI + "/"): return f"REFUSE : je suis sur « {b} », pas sur une de mes branches"
    pb = _controle_texte(titre + "\n" + texte, "proposition")
    if pb: return "REFUSE : " + " ; ".join(pb)
    if not re.search(r"(?i)non ex[ée]cut[ée]|r[ée]sultat|test", texte): return "REFUSE : le texte doit dire quels tests ont ete reellement executes et leur resultat, ou « non execute »."
    c, s = _gh("pr", "create", "-R", depot, "--head", b, "--base", _principale(d), "--title", titre, "--body", texte, dossier=d)
    return ("OK : proposition ouverte " + s.splitlines()[-1]) if c == 0 else "ERREUR : " + s

def lire_propositions(depot):
    """Les Pull Requests ouvertes (les miennes et celles des autres IA)."""
    c, s = _gh("pr", "list", "-R", depot, "--state", "open", "--limit", "50", "--json", "number,title,headRefName")
    if c != 0: return "ERREUR : " + s
    L = json.loads(s or "[]")
    return "OK : " + (str(len(L)) + " proposition(s)\n" + "\n".join(f"- n°{x['number']} : {x['title']} (branche {x['headRefName']})" for x in L) if L else "aucune proposition ouverte")

def lire_proposition(depot, numero):
    """Le texte et les modifications d'une Pull Request, pour la relire."""
    c, s = _gh("pr", "view", str(int(numero)), "-R", depot, "--json", "title,body,headRefName,files")
    if c != 0: return "ERREUR : " + s
    x = json.loads(s); c2, diff = _gh("pr", "diff", str(int(numero)), "-R", depot)
    return f"OK : n°{numero} « {x['title']} » (branche {x['headRefName']})\n{(x.get('body') or '').strip()[:2000]}\n\nfichiers : " + ", ".join(f["path"] for f in x.get("files", [])) + "\n\nMODIFICATIONS :\n" + (diff[:7000] if c2 == 0 else "illisibles : " + diff)

def lire_relectures(depot, numero):
    """Les commentaires deposes sur une Pull Request (les relectures des autres IA sur mon travail, par exemple)."""
    c, s = _gh("pr", "view", str(int(numero)), "-R", depot, "--json", "comments")
    if c != 0: return "ERREUR : " + s
    L = json.loads(s).get("comments", [])
    if not L: return "OK : aucun commentaire sur cette proposition"
    return "OK : " + str(len(L)) + " commentaire(s)\n" + "\n\n".join(f"--- commentaire {i} ---\n{(x.get('body') or '').strip()[:6000]}" for i, x in enumerate(L, 1))

def relire(depot, numero, texte):
    """Depose ma relecture (commentaire) sur la Pull Request d'une autre IA : erreurs trouvees, tests manquants, affirmations non prouvees."""
    c, s = _gh("pr", "view", str(int(numero)), "-R", depot, "--json", "headRefName")
    if c != 0: return "ERREUR : " + s
    if json.loads(s)["headRefName"].startswith(MOI + "/"): return "REFUSE : je ne relis pas mon propre travail ; une autre IA doit le faire"
    pb = _controle_texte(texte, "relecture")
    if pb: return "REFUSE : " + " ; ".join(pb)
    c, s = _gh("pr", "comment", str(int(numero)), "-R", depot, "--body", f"Relecture par {MOI} (modele local Qwen) :\n\n" + texte)
    return ("OK : relecture deposee " + s.splitlines()[-1]) if c == 0 else "ERREUR : " + s
