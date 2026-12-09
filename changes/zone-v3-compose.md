---
art: neu
warum: Der geschützte Bereich V3 braucht ein eigenes, abgeschottetes Netz, und gefälschte Absenderadressen dürfen weder Netzfilter noch Anmeldesperre umgehen.
---

Mit `docker compose --profile v3 up` startet der geschützte Bereich V3 mit
eigener Datenbank und eigenem Netz. Beide Bereiche laufen hinter einem
Proxy; nur dessen Angaben zur Absenderadresse werden geglaubt.
