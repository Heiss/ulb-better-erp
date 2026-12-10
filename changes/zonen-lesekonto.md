---
art: neu
warum: Der geschützte Bereich V3 soll Daten aus dem normalen Bereich nur lesen können, damit kein Weg zurück entsteht, über den V3 etwas verändert oder abfließen lässt.
---

Betrieb: Der normale Bereich vergibt ein Lesekonto mit Schlüssel für den geschützten Bereich V3. Es darf nur lesen; jede ändernde Anfrage wird abgelehnt. V3 startet nur mit diesem Schlüssel. Die interne Adresse dafür lässt sich getrennt vom Link für den Browser einstellen.
