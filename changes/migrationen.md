---
art: geändert
warum: Bei mehreren Servern oder einem versehentlich älteren Programmstand darf ein Update die Datenbank nicht beschädigen.
---

Updates der Datenbank laufen abgesichert: Es aktualisiert immer nur ein Prozess, und eine ältere Version startet nicht auf einer Datenbank, die eine neuere Version schon umgestellt hat.
