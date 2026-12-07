# Modern: Varianten, Abstände und Pflichtregeln

Stand 7.12.2026. Zusammenfassung von Carmen als Info für Julian.

## Modern-Varianten (je 2 Seiten A4)

- **standard** (rot): Grundform. Name links, Foto 3:4 rechts, Kernkompetenzen als eigener Abschnitt.
- **blau**: wie standard, nur in Blau (#3768B0).
- **zentriert** (blau): kleines ovales Foto (20 mm) über dem zentrierten Namen, Kurzprofil in einer schmaleren Spalte (78 %).
- **oval-rechts** (blau): Name zentriert, Kurzprofil im Blocksatz ab dem linken Rand, ovales Foto 42 mm oben rechts.
- **oval-kompetenzen** (blau, neu): Kopf wie oval-rechts. Bis 7 Kompetenzen stehen als Zeile mit «·» unter dem Kurzprofil, der Abschnitt Kernkompetenzen fällt weg. Je Bewerbung höchstens 3 Projekte und 3 Engagements, passend zur Stelle ausgewählt.
- Dazu **onepager/blau**: der Onepager in Blau, mit Kurzprofil, Blocksatz und Seitenfüllung aus modern.

## Festgehaltene Abstände

Für alle modern-Varianten:

- Kopf → Kurzprofil 24 pt. Kurzprofil → erste Linie 23 pt, damit oben und unten gleich viel Luft ist.
- Kernkompetenzen mittig im Abschnitt, oben und unten je etwa 15 pt.
- Abschnitt: 16 pt vor der Linie, 11 pt nach der Überschrift.
- Gruppentitel → erste Station 16 pt (plus etwas Dehnung).
- Zwischen Stationen sichtbar 20 pt (22 pt eingestellt), ohne Dehnung.
- Zwischen Stichpunkten 10 pt.
- Ausbildung 13 pt, übrige Einträge 16 pt.
- Seite 2: Kopf → erster Titel sichtbar 24 pt.
- Restplatz wird verteilt: Abschnitte und Einträge dehnen sich, Gruppen nur wenig, unten auf der Seite darf Luft bleiben.

Pro Variante:

- zentriert: Kurzprofil oben und unten je etwa 10 pt.
- oval-rechts: Kontakt → Kurzprofil und Kurzprofil → Linie je 20 pt sichtbar.
- oval-kompetenzen: Kurzprofil → Kompetenzzeile 18 pt.
- Julians Inhalt in oval-kompetenzen: Stationen 16 pt statt 22 pt, damit die ganze Berufserfahrung auf Seite 1 passt. Das ist eine Einstellung für seinen Inhalt, nicht für den Stil.

## Gemeinsamer Nenner

- Onepager-Design: Schrift Archivo, jeder Abschnitt zwischen zwei feinen Linien.
- Berufserfahrung in Gruppen: farbiger Titel, darunter «Organisationen | Zeitraum», darunter die Stationen.
- Beide Seiten sind bis unten gefüllt.
- Jede weitere Seite beginnt mit einem kompakten Kopf: Name, Titel, Kontaktzeile.
- Kurzprofil im Blocksatz mit etwas grösserem Zeilenabstand.
- Farben: rot (standard) oder blau (#3768B0).

## Was unbedingt sein muss (sonst bricht der Bau ab)

- Genau 2 Seiten. Die Schrift wird nie verkleinert, stattdessen wird der Inhalt gekürzt.
- Seite 2 beginnt ausdrücklich, mit `new_page` bei einer Gruppe oder mit `page_break_before`.
- Kurzprofil höchstens 5 Zeilen, jede Zeile zu 95–100 % gefüllt (ausser bei `allow_thin`).
- 1–4 Stichpunkte pro Eintrag, und jede Station hat gleich viele.
- In oval-kompetenzen: höchstens 7 Kompetenzen auf höchstens 2 Zeilen, höchstens 3 Projekte und 3 Engagements.
- Pro Stelle anpassbar: Kompetenzen, Projekte und Engagements wählt jede Bewerbung in ihrer `application.toml` aus (`competencies`, `project_ids`, `engagement_ids`).
- Nur belegte Inhalte: Alles stammt aus dem geprüften Harvard-CV bzw. aus `stations.toml`. Nichts wird erfunden.
