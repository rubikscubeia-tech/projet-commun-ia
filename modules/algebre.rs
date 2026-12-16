fn nb(v: f64) -> String {
    if v == 0.0 {
        return "0".to_string();
    }
    let r = v.round();
    if (v - r).abs() <= 1e-9 * v.abs().max(1.0) && r.abs() < 1e15 {
        return format!("{}", r as i64);
    }
    let s = format!("{:.9}", v);
    let s = s.trim_end_matches('0').trim_end_matches('.').to_string();
    if s == "-0" || s.is_empty() { "0".to_string() } else { s }
}

fn reel(s: &str, nom: &str) -> Result<f64, String> {
    let t = s.trim().replace(',', ".");
    match t.parse::<f64>() {
        Ok(v) if v.is_finite() => Ok(v),
        _ => Err(format!(
            "La valeur « {} » pour {} n'est pas un nombre valide : ecrivez par exemple 2.5 ou -3.",
            s, nom
        )),
    }
}

fn entier(s: &str, nom: &str) -> Result<i128, String> {
    let t = s.trim();
    match t.parse::<i128>() {
        Ok(v) if v.abs() <= 1_000_000_000_000_000_000i128 => Ok(v),
        _ => Err(format!(
            "La valeur « {} » pour {} doit etre un nombre entier (par exemple 12 ou -7), sans virgule et de valeur absolue au plus 10^18.",
            s, nom
        )),
    }
}

fn exactement(args: &[&str], n: usize, usage: &str) -> Result<(), String> {
    if args.len() != n {
        Err(format!(
            "Il faut exactement {} valeur(s), vous en avez donne {}. Usage : {}",
            n,
            args.len(),
            usage
        ))
    } else {
        Ok(())
    }
}

fn reels(args: &[&str], noms: &[&str], usage: &str) -> Result<Vec<f64>, String> {
    exactement(args, noms.len(), usage)?;
    let mut v = Vec::new();
    for (i, a) in args.iter().enumerate() {
        v.push(reel(a, noms[i])?);
    }
    Ok(v)
}

fn entiers(args: &[&str], noms: &[&str], usage: &str) -> Result<Vec<i128>, String> {
    exactement(args, noms.len(), usage)?;
    let mut v = Vec::new();
    for (i, a) in args.iter().enumerate() {
        v.push(entier(a, noms[i])?);
    }
    Ok(v)
}

fn pgcd_i(a: i128, b: i128) -> i128 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

fn bezout_i(a: i128, b: i128) -> (i128, i128, i128) {
    let (mut r0, mut r1) = (a, b);
    let (mut s0, mut s1) = (1i128, 0i128);
    let (mut t0, mut t1) = (0i128, 1i128);
    while r1 != 0 {
        let q = r0 / r1;
        let r2 = r0 - q * r1;
        r0 = r1;
        r1 = r2;
        let s2 = s0 - q * s1;
        s0 = s1;
        s1 = s2;
        let t2 = t0 - q * t1;
        t0 = t1;
        t1 = t2;
    }
    if r0 < 0 {
        (-r0, -s0, -t0)
    } else {
        (r0, s0, t0)
    }
}

fn inverse_mod(a: i128, m: i128) -> Option<i128> {
    let (g, u, _) = bezout_i(a.rem_euclid(m), m);
    if g != 1 {
        None
    } else {
        Some(u.rem_euclid(m))
    }
}

fn lineaire(args: &[&str]) -> Result<String, String> {
    let v = reels(args, &["a", "b"], "lineaire 2 -6  (resout 2x - 6 = 0)")?;
    let (a, b) = (v[0], v[1]);
    if a == 0.0 {
        return if b == 0.0 {
            Err("Avec a = 0 et b = 0 tout nombre est solution ; l'equation est indeterminee. Donnez un a non nul.".to_string())
        } else {
            Err("Avec a = 0 et b non nul il n'y a aucune solution. Donnez un a different de 0.".to_string())
        };
    }
    Ok(format!("Equation {}x + {} = 0 : solution x = {} (sans unite).", nb(a), nb(b), nb(-b / a)))
}

fn quadratique(args: &[&str]) -> Result<String, String> {
    let v = reels(args, &["a", "b", "c"], "quadratique 1 -3 2  (resout x^2 - 3x + 2 = 0)")?;
    let (a, b, c) = (v[0], v[1], v[2]);
    if a == 0.0 {
        return Err("a vaut 0 : ce n'est pas une equation du second degre. Donnez un a non nul ou utilisez l'ordre lineaire.".to_string());
    }
    let d = b * b - 4.0 * a * c;
    let tete = format!("Equation {}x^2 + {}x + {} = 0, discriminant = {}. ", nb(a), nb(b), nb(c), nb(d));
    if d > 0.0 {
        let s = d.sqrt();
        let q = -(b + if b >= 0.0 { s } else { -s }) / 2.0;
        let (mut x1, mut x2) = (q / a, c / q);
        if x1 > x2 {
            std::mem::swap(&mut x1, &mut x2);
        }
        Ok(format!("{}Deux solutions reelles : x1 = {} et x2 = {} (sans unite).", tete, nb(x1), nb(x2)))
    } else if d == 0.0 {
        Ok(format!("{}Une solution double : x = {} (sans unite).", tete, nb(-b / (2.0 * a))))
    } else {
        let re = -b / (2.0 * a);
        let im = (-d).sqrt() / (2.0 * a).abs();
        Ok(format!(
            "{}Pas de solution reelle ; deux solutions complexes : x = {} + {}i et x = {} - {}i (sans unite).",
            tete, nb(re), nb(im), nb(re), nb(im)
        ))
    }
}

fn systeme2(args: &[&str]) -> Result<String, String> {
    let v = reels(args, &["a", "b", "e", "c", "d", "f"], "systeme2 1 1 3 1 -1 1  (x + y = 3 et x - y = 1)")?;
    let det = v[0] * v[4] - v[1] * v[3];
    if det.abs() <= 1e-12 * (v[0] * v[4]).abs().max((v[1] * v[3]).abs()) || det == 0.0 {
        return Err("Le determinant est nul : les deux equations sont paralleles ou identiques, il n'y a pas de solution unique. Changez les coefficients.".to_string());
    }
    let x = (v[2] * v[4] - v[1] * v[5]) / det;
    let y = (v[0] * v[5] - v[2] * v[3]) / det;
    Ok(format!("Systeme ax+by=e, cx+dy=f : determinant = {}, x = {} et y = {} (sans unite).", nb(det), nb(x), nb(y)))
}

fn det3(m: &[[f64; 3]; 3]) -> f64 {
    m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
        - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0])
}

fn systeme3(args: &[&str]) -> Result<String, String> {
    let v = reels(
        args,
        &["a1", "b1", "c1", "d1", "a2", "b2", "c2", "d2", "a3", "b3", "c3", "d3"],
        "systeme3 1 1 1 6 0 2 5 -4 2 5 -1 27  (3 lignes a b c d pour ax+by+cz=d)",
    )?;
    let mut m = [[0.0; 3]; 3];
    let mut s = [0.0; 3];
    for i in 0..3 {
        for j in 0..3 {
            m[i][j] = v[i * 4 + j];
        }
        s[i] = v[i * 4 + 3];
    }
    let d = det3(&m);
    let mut ma = m;
    for l in ma.iter_mut() {
        for e in l.iter_mut() {
            *e = e.abs();
        }
    }
    if d == 0.0 || d.abs() <= 1e-12 * det3(&ma) {
        return Err("Le determinant est nul : le systeme n'a pas de solution unique. Verifiez qu'aucune equation n'est combinaison des autres.".to_string());
    }
    let mut sol = [0.0; 3];
    for k in 0..3 {
        let mut mk = m;
        for i in 0..3 {
            mk[i][k] = s[i];
        }
        sol[k] = det3(&mk) / d;
    }
    Ok(format!("Systeme 3x3 : determinant = {}, x = {}, y = {}, z = {} (sans unite).", nb(d), nb(sol[0]), nb(sol[1]), nb(sol[2])))
}

fn cubique(args: &[&str]) -> Result<String, String> {
    let v = reels(args, &["a", "b", "c", "d"], "cubique 1 -6 11 -6  (x^3 - 6x^2 + 11x - 6 = 0)")?;
    let (a, b, c, d) = (v[0], v[1], v[2], v[3]);
    if a == 0.0 {
        return Err("a vaut 0 : ce n'est pas une equation du troisieme degre. Donnez un a non nul ou utilisez l'ordre quadratique.".to_string());
    }
    let p = (3.0 * a * c - b * b) / (3.0 * a * a);
    let q = (2.0 * b * b * b - 9.0 * a * b * c + 27.0 * a * a * d) / (27.0 * a * a * a);
    let delta = -(4.0 * p * p * p + 27.0 * q * q);
    let echelle = (4.0 * p * p * p).abs().max(27.0 * q * q).max(1e-300);
    let decal = -b / (3.0 * a);
    let mut racines: Vec<f64>;
    let genre;
    let mut complexes = false;
    if delta.abs() <= 1e-12 * echelle {
        if p.abs() < 1e-14 && q.abs() < 1e-14 {
            racines = vec![decal];
            genre = "une racine triple";
        } else {
            racines = vec![3.0 * q / p + decal, -3.0 * q / (2.0 * p) + decal];
            genre = "une racine double et une racine simple";
        }
    } else if delta > 0.0 {
        let r = 2.0 * (-p / 3.0).sqrt();
        let arg = (3.0 * q / (2.0 * p) * (-3.0 / p).sqrt()).clamp(-1.0, 1.0);
        let th = arg.acos() / 3.0;
        racines = (0..3)
            .map(|k| r * (th - 2.0 * std::f64::consts::PI * k as f64 / 3.0).cos() + decal)
            .collect();
        genre = "trois racines reelles distinctes";
    } else {
        let s = (q * q / 4.0 + p * p * p / 27.0).sqrt();
        let u = (-q / 2.0 + s).cbrt();
        let w = (-q / 2.0 - s).cbrt();
        racines = vec![u + w + decal];
        genre = "une seule racine reelle (les deux autres sont complexes)";
        complexes = true;
    }
    for r in racines.iter_mut() {
        for _ in 0..3 {
            let f = ((a * *r + b) * *r + c) * *r + d;
            let fp = (3.0 * a * *r + 2.0 * b) * *r + c;
            if fp != 0.0 && f.is_finite() {
                let n = *r - f / fp;
                if n.is_finite() {
                    *r = n;
                }
            }
        }
    }
    racines.sort_by(|x, y| x.partial_cmp(y).unwrap());
    let liste: Vec<String> = racines.iter().map(|r| nb(*r)).collect();
    let mut suite = String::new();
    if complexes {
        let r = racines[0];
        let b2 = b + a * r;
        let e = c + r * b2;
        let re = -b2 / (2.0 * a);
        let im = (4.0 * a * e - b2 * b2).abs().sqrt() / (2.0 * a.abs());
        suite = format!(" Racines complexes : {} + {}i et {} - {}i.", nb(re), nb(im), nb(re), nb(im));
    }
    Ok(format!("Equation du 3e degre : {}. Racines reelles : {} (sans unite).{}", genre, liste.join(" ; "), suite))
}

fn pgcd(args: &[&str]) -> Result<String, String> {
    let v = entiers(args, &["a", "b"], "pgcd 84 36")?;
    if v[0] == 0 && v[1] == 0 {
        return Err("Les deux nombres valent 0 : le PGCD n'est pas defini. Donnez au moins un nombre non nul.".to_string());
    }
    Ok(format!("PGCD({}, {}) = {} (sans unite).", v[0], v[1], pgcd_i(v[0], v[1])))
}

fn ppcm(args: &[&str]) -> Result<String, String> {
    let v = entiers(args, &["a", "b"], "ppcm 4 6")?;
    if v[0] == 0 || v[1] == 0 {
        return Err("Un des nombres vaut 0 : le PPCM n'est defini que pour des entiers non nuls. Corrigez la valeur.".to_string());
    }
    let g = pgcd_i(v[0], v[1]);
    match (v[0].abs() / g).checked_mul(v[1].abs()) {
        Some(m) => Ok(format!("PPCM({}, {}) = {} (sans unite).", v[0], v[1], m)),
        None => Err("Le resultat est trop grand. Utilisez des nombres plus petits.".to_string()),
    }
}

fn bezout(args: &[&str]) -> Result<String, String> {
    let v = entiers(args, &["a", "b"], "bezout 240 46")?;
    if v[0] == 0 && v[1] == 0 {
        return Err("Les deux nombres valent 0 : Bezout n'a pas de sens. Donnez au moins un nombre non nul.".to_string());
    }
    let (g, u, w) = bezout_i(v[0], v[1]);
    Ok(format!("Bezout : {}*({}) + {}*({}) = {} = PGCD (sans unite).", v[0], u, v[1], w, g))
}

fn modinv(args: &[&str]) -> Result<String, String> {
    let v = entiers(args, &["a", "m"], "modinv 3 11")?;
    if v[1] < 2 {
        return Err("Le module m doit etre un entier superieur ou egal a 2. Corrigez m.".to_string());
    }
    match inverse_mod(v[0], v[1]) {
        Some(i) => Ok(format!("L'inverse de {} modulo {} est {} (car {}*{} = 1 modulo {}).", v[0], v[1], i, v[0], i, v[1])),
        None => Err(format!("{} n'a pas d'inverse modulo {} car leur PGCD n'est pas 1. Choisissez un a premier avec m.", v[0], v[1])),
    }
}

fn congruence(args: &[&str]) -> Result<String, String> {
    let v = entiers(args, &["a", "b", "m"], "congruence 6 4 10  (resout 6x = 4 modulo 10)")?;
    let (a, b, m) = (v[0], v[1], v[2]);
    if m < 2 {
        return Err("Le module m doit etre un entier superieur ou egal a 2. Corrigez m.".to_string());
    }
    let g = pgcd_i(a, m);
    if b.rem_euclid(g) != 0 {
        return Err(format!("Aucune solution : le PGCD({}, {}) = {} ne divise pas {}. Changez b ou m.", a, m, g, b));
    }
    let m2 = m / g;
    let x0 = if m2 == 1 {
        0
    } else {
        let inv = inverse_mod((a / g).rem_euclid(m2), m2).unwrap_or(0);
        ((b / g).rem_euclid(m2) * inv).rem_euclid(m2)
    };
    let montrees = g.min(20);
    let sols: Vec<String> = (0..montrees).map(|k| (x0 + k * m2).to_string()).collect();
    let suite = if g > montrees { ", ..." } else { "" };
    Ok(format!(
        "{}x = {} (modulo {}) : x = {} modulo {} ; {} solution(s) entre 0 et {} : {}{}.",
        a, b, m, x0, m2, g, m - 1, sols.join(", "), suite
    ))
}

fn coefficients(args: &[&str]) -> Result<Vec<f64>, String> {
    let mut c = Vec::new();
    for (i, a) in args.iter().enumerate() {
        c.push(reel(a, &format!("le coefficient {}", i + 1))?);
    }
    Ok(c)
}

fn horner(args: &[&str]) -> Result<String, String> {
    if args.len() < 2 {
        return Err("Il faut x puis au moins un coefficient (du plus haut degre au plus bas). Usage : horner 2 1 0 -4  (x^2 - 4 en x = 2)".to_string());
    }
    let x = reel(args[0], "x")?;
    let c = coefficients(&args[1..])?;
    let mut r = 0.0;
    for k in &c {
        r = r * x + k;
    }
    if !r.is_finite() {
        return Err("Le resultat depasse les nombres representables. Utilisez un x plus petit.".to_string());
    }
    Ok(format!("Polynome de degre {} evalue en x = {} : P(x) = {} (sans unite).", c.len() - 1, nb(x), nb(r)))
}

fn newton(args: &[&str]) -> Result<String, String> {
    if args.len() < 3 {
        return Err("Il faut x0 puis au moins deux coefficients (du plus haut degre au plus bas). Usage : newton 1 1 0 -2  (racine de x^2 - 2 depuis x0 = 1)".to_string());
    }
    let mut x = reel(args[0], "x0")?;
    let c = coefficients(&args[1..])?;
    if c[0] == 0.0 {
        return Err("Le premier coefficient (plus haut degre) vaut 0. Donnez un coefficient non nul en premier.".to_string());
    }
    for it in 1..=200 {
        let (mut f, mut fp) = (0.0, 0.0);
        for k in &c {
            fp = fp * x + f;
            f = f * x + k;
        }
        if f == 0.0 {
            return Ok(format!("Racine trouvee : x = {} apres {} iteration(s) (sans unite).", nb(x), it));
        }
        if fp == 0.0 {
            return Err("La derivee s'annule au point atteint : Newton echoue. Choisissez un autre x0.".to_string());
        }
        let n = x - f / fp;
        if !n.is_finite() {
            return Err("La suite diverge. Choisissez un x0 plus proche d'une racine.".to_string());
        }
        if (n - x).abs() <= 1e-13 * n.abs().max(1.0) {
            return Ok(format!("Racine trouvee : x = {} apres {} iteration(s) (sans unite).", nb(n), it));
        }
        x = n;
    }
    Err("Pas de convergence en 200 iterations. Choisissez un autre x0 ; le polynome n'a peut-etre pas de racine reelle.".to_string())
}

fn deriver(args: &[&str]) -> Result<String, String> {
    if args.len() < 2 {
        return Err("Il faut au moins deux coefficients (du plus haut degre au plus bas). Usage : deriver 3 2 1  (derivee de 3x^2 + 2x + 1)".to_string());
    }
    let c = coefficients(args)?;
    let n = c.len() - 1;
    let mut termes: Vec<String> = Vec::new();
    for i in 0..n {
        let deg = n - 1 - i;
        let k = c[i] * (n - i) as f64;
        if k == 0.0 {
            continue;
        }
        let t = match deg {
            0 => nb(k),
            1 => format!("{}x", nb(k)),
            _ => format!("{}x^{}", nb(k), deg),
        };
        termes.push(t);
    }
    if termes.is_empty() {
        return Ok("Derivee : 0 (polynome constant, sans unite).".to_string());
    }
    let mut txt = termes[0].clone();
    for t in &termes[1..] {
        if let Some(reste) = t.strip_prefix('-') {
            txt.push_str(&format!(" - {}", reste));
        } else {
            txt.push_str(&format!(" + {}", t));
        }
    }
    Ok(format!("Derivee de degre {} : {} (sans unite).", n - 1, txt))
}

fn racinen(args: &[&str]) -> Result<String, String> {
    let v = reels(args, &["x", "n"], "racinen 27 3  (racine cubique de 27)")?;
    let (x, n) = (v[0], v[1]);
    if n.fract() != 0.0 || n < 2.0 || n > 100.0 {
        return Err("n doit etre un entier entre 2 et 100. Corrigez n.".to_string());
    }
    let pair = (n as i64) % 2 == 0;
    if x < 0.0 && pair {
        return Err("Une racine d'indice pair d'un nombre negatif n'est pas reelle. Donnez x positif ou un n impair.".to_string());
    }
    let r = if x < 0.0 { -(-x).powf(1.0 / n) } else { x.powf(1.0 / n) };
    Ok(format!("Racine {}-ieme de {} = {} (sans unite).", nb(n), nb(x), nb(r)))
}

fn rang(s: &str) -> Result<u32, String> {
    match s.trim().parse::<u32>() {
        Ok(n) if n >= 1 && n <= 100000 => Ok(n),
        _ => Err(format!("Le nombre de termes « {} » doit etre un entier entre 1 et 100000.", s)),
    }
}

fn arith(args: &[&str]) -> Result<String, String> {
    exactement(args, 3, "arith 3 4 10  (premier terme 3, raison 4, 10 termes)")?;
    let a = reel(args[0], "le premier terme")?;
    let r = reel(args[1], "la raison")?;
    let n = rang(args[2])?;
    let un = a + (n as f64 - 1.0) * r;
    let s = n as f64 * (a + un) / 2.0;
    Ok(format!("Suite arithmetique : dernier terme u{} = {}, somme des {} termes = {} (sans unite).", n, nb(un), n, nb(s)))
}

fn geo(args: &[&str]) -> Result<String, String> {
    exactement(args, 3, "geo 2 3 5  (premier terme 2, raison 3, 5 termes)")?;
    let a = reel(args[0], "le premier terme")?;
    let q = reel(args[1], "la raison")?;
    let n = rang(args[2])?;
    let un = a * q.powi(n as i32 - 1);
    let s = if q == 1.0 { a * n as f64 } else { a * (1.0 - q.powi(n as i32)) / (1.0 - q) };
    if !un.is_finite() || !s.is_finite() {
        return Err("Le resultat depasse les nombres representables. Reduisez la raison ou le nombre de termes.".to_string());
    }
    Ok(format!("Suite geometrique : dernier terme u{} = {}, somme des {} termes = {} (sans unite).", n, nb(un), n, nb(s)))
}

fn binome(args: &[&str]) -> Result<String, String> {
    let v = entiers(args, &["n", "k"], "binome 10 3  (3 parmi 10)")?;
    let (n, k) = (v[0], v[1]);
    if n < 0 || k < 0 || k > n {
        return Err("Il faut 0 <= k <= n. Corrigez n et k.".to_string());
    }
    let k = k.min(n - k);
    let mut r: i128 = 1;
    for i in 1..=k {
        r = match r.checked_mul(n - k + i) {
            Some(x) => x / i,
            None => return Err("Le resultat est trop grand. Utilisez des valeurs plus petites.".to_string()),
        };
    }
    Ok(format!("C({}, {}) = {} combinaisons (sans unite).", n, v[1], r))
}

fn factoriser(args: &[&str]) -> Result<String, String> {
    let v = entiers(args, &["n"], "factoriser 360")?;
    let mut n = v[0];
    if n < 2 || n > 1_000_000_000_000_000 {
        return Err("n doit etre un entier entre 2 et 1000000000000000. Corrigez n.".to_string());
    }
    let orig = n;
    let mut parts = Vec::new();
    let mut p: i128 = 2;
    while p * p <= n {
        let mut e = 0;
        while n % p == 0 {
            n /= p;
            e += 1;
        }
        if e == 1 {
            parts.push(p.to_string());
        } else if e > 1 {
            parts.push(format!("{}^{}", p, e));
        }
        p += if p == 2 { 1 } else { 2 };
    }
    if n > 1 {
        parts.push(n.to_string());
    }
    let premier = parts.len() == 1 && !parts[0].contains('^');
    Ok(format!(
        "{} = {}{} (sans unite).",
        orig,
        parts.join(" x "),
        if premier { " (nombre premier)" } else { "" }
    ))
}

fn logb(args: &[&str]) -> Result<String, String> {
    let v = reels(args, &["b", "y"], "logb 2 8  (resout 2^x = 8)")?;
    if v[0] <= 0.0 || v[0] == 1.0 {
        return Err("La base b doit etre strictement positive et differente de 1. Corrigez b.".to_string());
    }
    if v[1] <= 0.0 {
        return Err("y doit etre strictement positif pour que b^x = y ait une solution. Corrigez y.".to_string());
    }
    Ok(format!("Equation {}^x = {} : x = {} (sans unite).", nb(v[0]), nb(v[1]), nb(v[1].ln() / v[0].ln())))
}

pub fn ordres() -> Vec<(&'static str, &'static str)> {
    vec![
        ("lineaire", "Resout ax+b=0 : lineaire 2 -6"),
        ("quadratique", "Resout ax^2+bx+c=0, racines reelles ou complexes : quadratique 1 -3 2"),
        ("systeme2", "Systeme 2x2 ax+by=e, cx+dy=f (ordre a b e c d f) : systeme2 1 1 3 1 -1 1"),
        ("systeme3", "Systeme 3x3, trois lignes a b c d : systeme3 1 1 1 6 0 2 5 -4 2 5 -1 27"),
        ("cubique", "Racines reelles de ax^3+bx^2+cx+d=0 : cubique 1 -6 11 -6"),
        ("pgcd", "Plus grand diviseur commun : pgcd 84 36"),
        ("ppcm", "Plus petit multiple commun : ppcm 4 6"),
        ("bezout", "Coefficients de Bezout au+bv=PGCD : bezout 240 46"),
        ("modinv", "Inverse modulaire de a modulo m : modinv 3 11"),
        ("congruence", "Resout ax=b modulo m : congruence 6 4 10"),
        ("horner", "Evalue un polynome en x (coefficients du plus haut degre au plus bas) : horner 2 1 0 -4"),
        ("newton", "Racine reelle par Newton, x0 puis coefficients : newton 1 1 0 -2"),
        ("arith", "Suite arithmetique premier terme, raison, nombre de termes : arith 3 4 10"),
        ("geo", "Suite geometrique premier terme, raison, nombre de termes : geo 2 3 5"),
        ("binome", "Coefficient binomial C(n,k) : binome 10 3"),
        ("factoriser", "Decomposition en facteurs premiers : factoriser 360"),
        ("deriver", "Derivee d'un polynome (coefficients du plus haut degre au plus bas) : deriver 3 2 1"),
        ("racinen", "Racine n-ieme reelle de x : racinen 27 3"),
        ("logb", "Resout b^x=y par logarithme : logb 2 8"),
    ]
}

pub fn executer(ordre: &str, args: &[&str]) -> Result<String, String> {
    match ordre.trim().to_lowercase().as_str() {
        "lineaire" => lineaire(args),
        "quadratique" => quadratique(args),
        "systeme2" => systeme2(args),
        "systeme3" => systeme3(args),
        "cubique" => cubique(args),
        "pgcd" => pgcd(args),
        "ppcm" => ppcm(args),
        "bezout" => bezout(args),
        "modinv" => modinv(args),
        "congruence" => congruence(args),
        "horner" => horner(args),
        "newton" => newton(args),
        "arith" => arith(args),
        "geo" => geo(args),
        "binome" => binome(args),
        "factoriser" => factoriser(args),
        "logb" => logb(args),
        "deriver" => deriver(args),
        "racinen" => racinen(args),
        autre => Err(format!(
            "Ordre inconnu : « {} ». Consultez la liste des ordres disponibles et recommencez.",
            autre
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn t_lineaire() {
        assert!(executer("lineaire", &["2", "-6"]).unwrap().contains("x = 3"));
    }
    #[test]
    fn t_quadratique() {
        let r = executer("quadratique", &["1", "-3", "2"]).unwrap();
        assert!(r.contains("x1 = 1 et x2 = 2"));
    }
    #[test]
    fn t_complexe() {
        let r = executer("quadratique", &["1", "2", "5"]).unwrap();
        assert!(r.contains("-1 + 2i"));
    }
    #[test]
    fn t_systeme2() {
        let r = executer("systeme2", &["1", "1", "3", "1", "-1", "1"]).unwrap();
        assert!(r.contains("x = 2 et y = 1"));
    }
    #[test]
    fn t_systeme3() {
        let r = executer("systeme3", &["1", "1", "1", "6", "0", "2", "5", "-4", "2", "5", "-1", "27"]).unwrap();
        assert!(r.contains("x = 5, y = 3, z = -2"));
    }
    #[test]
    fn t_cubique() {
        let r = executer("cubique", &["1", "-6", "11", "-6"]).unwrap();
        assert!(r.contains("1 ; 2 ; 3"));
        let d = executer("cubique", &["1", "0", "-3", "2"]).unwrap();
        assert!(d.contains("-2 ; 1"));
    }
    #[test]
    fn t_pgcd_ppcm() {
        assert!(executer("pgcd", &["84", "36"]).unwrap().contains("= 12"));
        assert!(executer("ppcm", &["4", "6"]).unwrap().contains("= 12"));
    }
    #[test]
    fn t_bezout() {
        let r = executer("bezout", &["240", "46"]).unwrap();
        assert!(r.contains("= 2 = PGCD"));
    }
    #[test]
    fn t_modinv_congruence() {
        assert!(executer("modinv", &["3", "11"]).unwrap().contains("est 4"));
        assert!(executer("modinv", &["4", "8"]).is_err());
        let r = executer("congruence", &["6", "4", "10"]).unwrap();
        assert!(r.contains("4, 9"));
    }
    #[test]
    fn t_horner_newton() {
        assert!(executer("horner", &["2", "1", "0", "-4"]).unwrap().contains("P(x) = 0"));
        assert!(executer("newton", &["1", "1", "0", "-2"]).unwrap().contains("1.414213562"));
    }
    #[test]
    fn t_suites() {
        assert!(executer("arith", &["3", "4", "10"]).unwrap().contains("u10 = 39, somme des 10 termes = 210"));
        assert!(executer("geo", &["2", "3", "5"]).unwrap().contains("u5 = 162, somme des 5 termes = 242"));
    }
    #[test]
    fn t_binome_factoriser_logb() {
        assert!(executer("binome", &["10", "3"]).unwrap().contains("= 120"));
        assert!(executer("factoriser", &["360"]).unwrap().contains("2^3 x 3^2 x 5"));
        assert!(executer("logb", &["2", "8"]).unwrap().contains("x = 3"));
    }
    #[test]
    fn t_nouveaux() {
        assert!(executer("deriver", &["3", "2", "1"]).unwrap().contains("6x + 2"));
        assert!(executer("deriver", &["1", "0", "-4", "5"]).unwrap().contains("3x^2 - 4"));
        assert!(executer("racinen", &["27", "3"]).unwrap().contains("= 3 "));
        assert!(executer("racinen", &["-8", "3"]).unwrap().contains("= -2 "));
        assert!(executer("racinen", &["-4", "2"]).is_err());
        let c = executer("cubique", &["1", "0", "0", "-1"]).unwrap();
        assert!(c.contains("Racines reelles : 1 ") && c.contains("-0.5 + 0.866025404i"));
        let g = executer("congruence", &["0", "0", "1000000"]).unwrap();
        assert!(g.contains("1000000 solution(s)") && g.contains("..."));
        assert!(executer("systeme2", &["1", "2", "3", "2", "4", "7"]).is_err());
    }
    #[test]
    fn t_exemples_de_ordres() {
        for (nom, mode) in ordres() {
            let exemple = mode.rsplit(" : ").next().unwrap();
            let mots: Vec<&str> = exemple.split_whitespace().collect();
            assert_eq!(mots[0], nom);
            let r = executer(nom, &mots[1..]);
            assert!(r.is_ok(), "l'exemple de l'ordre {} echoue : {:?}", nom, r);
        }
    }
    #[test]
    fn t_valeurs_extremes() {
        let r = executer("ppcm", &["1234567890", "9876543210"]).unwrap();
        assert!(r.contains("= 135480701236261410"));
        assert!(executer("binome", &["30", "15"]).unwrap().contains("= 155117520"));
        let q = executer("quadratique", &["1", "-100000000", "1"]).unwrap();
        assert!(q.contains("x1 = 0.00000001 et x2 = 100000000"));
        assert!(executer("geo", &["1", "10", "400"]).is_err());
        assert!(executer("binome", &["1000000000000000000", "500000000000000000"]).is_err());
        assert!(executer("pgcd", &["1000000000000000001", "1"]).is_err());
    }
    #[test]
    fn t_erreurs() {
        assert!(executer("lineaire", &["0", "1"]).is_err());
        assert!(executer("quadratique", &["0", "1", "1"]).is_err());
        assert!(executer("systeme2", &["1", "2", "3", "2", "4", "6"]).is_err());
        assert!(executer("inconnu", &[]).is_err());
        let n = ordres().len();
        assert!(n >= 12 && n <= 20);
    }
}
