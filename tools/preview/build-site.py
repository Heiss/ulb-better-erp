import json, sys, subprocess, datetime, shutil, os
site, data_path, repo = sys.argv[1:4]
m = json.load(open(f'{site}/build/.vite/manifest.json'))['resources/js/app.tsx']
data = json.load(open(data_path))
commit = subprocess.check_output(['git', '-C', repo, 'rev-parse', 'HEAD'], text=True).strip()
date = subprocess.check_output(['git', '-C', repo, 'log', '-1', '--format=%cs'], text=True).strip()
data['meta'] = {'commit': commit, 'date': date, 'entry': m['file']}
with open(f'{site}/data.js', 'w') as f:
    f.write('window.__ULB_PREVIEW = ' + json.dumps(data, ensure_ascii=False) + ';\n')
shutil.copy(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'shim.js'), f'{site}/shim.js')
css = ''.join(f'<link rel="stylesheet" href="build/{c}">\n' for c in m['css'])
html = f'''<!DOCTYPE html>
<html lang="de">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ULB-BETTER-ERP Vorschau</title>
<meta name="claude:search" content="Klickbare Vorschau der Plattform ULB-BETTER-ERP auf dem aktuellen Stand von main, mit Demodaten. Man klickt sich durch Navigation, Räume, Suche, Änderungen und Anmeldung wie in der echten Anwendung und wechselt unten rechts das Konto. Aufgezeichnete Serverantworten, gespeichert wird nichts.">
{css}<script src="data.js"></script>
<script src="shim.js"></script>
<script type="module" src="build/{m['file']}"></script>
</head>
<body class="antialiased">
<script data-page="app" type="application/json"></script>
<script>window.__ulbPreviewBoot();</script>
<div id="app"></div>
</body>
</html>
'''
open(f'{site}/index.html', 'w').write(html)
shutil.rmtree(f'{site}/build/.vite', ignore_errors=True)
print(commit, date)
