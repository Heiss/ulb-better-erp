---
art: neu
warum: Die Plattform soll sich mit einem Befehl starten lassen, auch auf einem Rechner mit höchstens 16 GB Arbeitsspeicher.
---

Die Plattform startet mit `docker compose up` vollständig: Datenbank,
Anwendung und Hintergrundaufgaben, Geheimnisse werden beim ersten Start
erzeugt. Mit `docker compose --env-file demo.env up` startet eine Demo-Instanz mit
Demodaten.
