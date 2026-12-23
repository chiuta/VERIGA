#!/usr/bin/env python3
"""Inserează/actualizează meta CSP (cu hash) în index.html: `python3 web/stamp-site-csp.py index.html [--check]`."""
import base64, hashlib, re, sys

path = sys.argv[1]
check = '--check' in sys.argv
s = open(path, encoding='utf-8').read()
CSP_RE = r'<meta http-equiv="Content-Security-Policy"[^>]*>'
old = re.search(CSP_RE, s)
upgrade = bool(old and 'upgrade-insecure-requests' in old.group(0))   # directiva pusă de kit se păstrează
def inline_scripts(doc):
    """Toate scripturile inline executabile (și stratul fff-compat / modulul fff-imp, adăugate de tools/compat/lower.mjs); JSON și JSON-LD nu se execută."""
    out = []
    for m in re.finditer(r"<script\b([^>]*)>(.*?)</script>", doc, re.S):
        if re.search(r"\bsrc\s*=", m.group(1)): continue
        t = re.search(r"\btype\s*=\s*[\"']?([^\"'\s>]*)", m.group(1))
        if t and t.group(1).lower() not in ("", "text/javascript", "application/javascript", "module"): continue
        out.append(m.group(2))
    return out
def without_scripts(doc):
    """Documentul fără corpul scripturilor. Un «<style>» scris într-un comentariu sau într-un șir din cod nu este un element de stil: un regex peste tot documentul îl lua drept început
    de bloc, hash-ul ieșea pentru un text greșit, iar browserul bloca stilul real al paginii (pagina apărea fără aspect, fără nicio eroare la verificarea --check)."""
    return re.sub(r"<script\b[^>]*>.*?</script>", "", doc, flags=re.S | re.I)
scripts = inline_scripts(s)
styles = [m.group(1) for m in re.finditer(r'<style[^>]*>(.*?)</style>', without_scripts(s), re.S | re.I)]
h = lambda t: "'sha256-" + base64.b64encode(hashlib.sha256(t.encode('utf-8')).digest()).decode() + "'"
csp = ("default-src 'none'; script-src " + ' '.join(h(t) for t in scripts) + "; style-src " + ' '.join(h(t) for t in styles) +
       "; img-src 'self' data:; media-src 'self'; font-src 'self'; connect-src 'none'; base-uri 'none'; form-action 'none'; manifest-src 'none'") + ('; upgrade-insecure-requests' if upgrade else '')
meta = '<meta http-equiv="Content-Security-Policy" content="' + csp + '">'
# aceeași politică în altă ordine a hash-urilor (ex. pusă de fff-kit): se păstrează, ca amprenta data-fff-hash să rămână valabilă
def canon(c): return sorted(sorted(d.split()) for d in c.split(';') if d.strip())
if old:
    cur = re.search(r'content="([^"]*)"', old.group(0))
    if cur and canon(cur.group(1)) == canon(csp): meta = old.group(0)
# meta existent se înlocuiește pe loc (kitul poate pune alte <meta> între charset și CSP)
new = re.sub(CSP_RE, lambda m: meta, s, count=1) if old else s.replace('<meta charset="utf-8">\n', '<meta charset="utf-8">\n' + meta + '\n', 1)
if check:
    ok = new == open(path, encoding='utf-8').read()
    print('CSP ok' if ok else 'CSP învechit: rulează python3 web/stamp-site-csp.py index.html')
    sys.exit(0 if ok else 1)
open(path, 'w', encoding='utf-8').write(new)
print('CSP:', csp[:90], '…')
