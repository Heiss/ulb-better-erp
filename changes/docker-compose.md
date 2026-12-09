---
art: neu
warum: Die Plattform soll sich mit einem Befehl starten lassen, auch auf einem Rechner mit höchstens 16 GB Arbeitsspeicher; der geschützte Bereich V3 braucht ein eigenes, abgeschottetes Netz.
---

`docker compose up` startet die Plattform vollständig, Geheimnisse
entstehen beim ersten Start. `--env-file demo.env` startet eine Demo mit
Demodaten, `--profile v3` zusätzlich den geschützten Bereich V3 mit eigener
Datenbank und eigenem Netz.
