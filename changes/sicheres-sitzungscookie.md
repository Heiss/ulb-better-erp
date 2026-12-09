---
art: geändert
warum: Unter einer echten Adresse ohne https würde das Sitzungscookie auch unverschlüsselt übertragen und ließe sich mitlesen.
---

Im Produktivbetrieb startet die Plattform nur noch, wenn das Sitzungscookie ausschließlich über HTTPS gesendet wird; lokal unter localhost startet sie wie bisher.
