# Vorlage: Krone auf einem Kopf (Masse der Minecraft-Spielfigur), zum Anprobieren und Ansehen.
# Malen:       blockforge paint <datei>.bf --mat-set minecraft/ruestung --repack 10 -o fertig --name probe
# Ausliefern:  blockforge edit fertig/probe.geo.json --delete "figur*" -o fertig --name krone
# Regeln: glattes Band, wenige klare Zacken, ein Stein vorn. Zacken in Stufen 3, 2, 1 (schmaler sieht wie eine Kerze aus).

model krone
texture 128x128
style noise 0.05 edge 0.15 shade 0.3

bone figur_kopf pivot 0 24 0
  cube kopf size 8 8 8 at 0 24 0 color #b98a68
  mark figur_kopf.kopf front 1 4 2 1 #f2f2f2
  mark figur_kopf.kopf front 5 4 2 1 #f2f2f2
  mark figur_kopf.kopf front 2 4 1 1 #2f4f7a
  mark figur_kopf.kopf front 5 4 1 1 #2f4f7a

bone armorHead pivot 0 24 0
  cube gold_band size 9.4 2.6 9.4 at 0 30.2 0 color #d49324
  cube gold_rand size 10 1 10 at 0 29.7 0 color #d49324
  cube stoff_futter size 8.4 1.6 8.4 at 0 31.9 0 color #7d1f33

  # vorn und hinten: hohe Mittelzacke
  cube gold_vorn1 size 3.4 2.2 1.2 at 0 32.3 -4.3 color #d49324
  cube gold_vorn2 size 2.2 1.8 1 at 0 34 -4.3 color #d49324
  cube gold_vorn3 size 1.2 1.6 0.8 at 0 35.4 -4.3 color #d49324
  cube gold_hinten1 size 3.4 2 1.2 at 0 32.3 4.3 color #d49324
  cube gold_hinten2 size 2 1.6 1 at 0 34 4.3 color #d49324
  # Seiten
  cube gold_rechts1 size 1.2 2 3.4 at 4.3 32.3 0 color #d49324
  cube gold_rechts2 size 1 1.6 2 at 4.3 34 0 color #d49324
  cube gold_links1 size 1.2 2 3.4 at -4.3 32.3 0 color #d49324
  cube gold_links2 size 1 1.6 2 at -4.3 34 0 color #d49324
  # Ecken: kürzere Zacken
  cube gold_ecke1 size 1.9 1.7 1.9 at 3.9 32.2 -3.9 color #d49324
  cube gold_ecke2 size 1.9 1.7 1.9 at -3.9 32.2 -3.9 color #d49324
  cube gold_ecke3 size 1.9 1.7 1.9 at 3.9 32.2 3.9 color #d49324
  cube gold_ecke4 size 1.9 1.7 1.9 at -3.9 32.2 3.9 color #d49324
  # der eine Stein, in seiner Fassung
  cube gold_fassung size 3 3 1 at 0 29.9 -5 color #d49324
  cube kristall_stein size 1.8 1.8 1 at 0 30.5 -5.4 color #8450d8

# Kopf drehen und senken zum Prüfen
anim idle length 4 loop
  swing figur_kopf rot y 20
  swing armorHead rot y 20
