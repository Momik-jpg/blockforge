# Vorlage: Rüstung an einer Figur (Masse der Minecraft-Spielfigur), zum Anprobieren und Ansehen.
# Die Knochen armor… heissen wie in GeckoLib, ihre Drehpunkte gibt Minecraft vor. Nicht verschieben.
# Malen:       blockforge paint <datei>.bf --mat-set minecraft/ruestung --repack 10 -o fertig --name probe
# Ausliefern:  blockforge edit fertig/probe.geo.json --delete "figur*" -o fertig --name ruestung
# Die Würfelnamen bestimmen das Material: stahl_ gold_ leder_ stoff_ kristall_.
# Regeln: ein Blickfang (hier der Stein auf der Brust), sonst wenige grosse, ruhige Platten.

model ruestung
texture 256x256
style noise 0.05 edge 0.15 shade 0.3

# --- Figur (wird nicht ausgeliefert) ---
bone figur_kopf pivot 0 24 0
  cube kopf size 8 8 8 at 0 24 0 color #b98a68
  mark figur_kopf.kopf front 1 4 2 1 #f2f2f2
  mark figur_kopf.kopf front 5 4 2 1 #f2f2f2
  mark figur_kopf.kopf front 2 4 1 1 #2f4f7a
  mark figur_kopf.kopf front 5 4 1 1 #2f4f7a
bone figur_rumpf pivot 0 24 0
  cube rumpf size 7.9 12 4 at 0 12.1 0 color #4a5560
bone figur_arm_r pivot 5 22 0
  cube arm size 4 12 4 at 6 12 0 color #b98a68
mirror figur_arm_r -> figur_arm_l
bone figur_bein_r pivot 2 12 0
  cube bein size 3.8 11.9 3.9 at 2 0 0 color #39424c
mirror figur_bein_r -> figur_bein_l

# --- Helm: Haube, Stirnreif, Nasenschutz, Wangen, Nacken ---
bone armorHead pivot 0 24 0
  cube stahl_haube size 9.4 2.4 9.4 at 0 30.9 0 color #8b98a7
  cube stahl_kuppe size 7.2 1.2 7.6 at 0 32.9 0 color #8b98a7
  cube gold_kamm size 1.4 1.5 8.4 at 0 33.4 0.3 color #d49324
  cube gold_reif size 10 1.2 10 at 0 29.9 0 color #d49324
  cube stahl_nase size 1.5 3.4 1 at 0 27 -4.7 color #8b98a7
  cube stahl_wange_r size 1.2 6.2 6.4 at 4.3 24.3 1.1 color #8b98a7
  cube stahl_wange_l size 1.2 6.2 6.4 at -4.3 24.3 1.1 color #8b98a7
  cube stahl_nacken size 8.2 5.6 1.2 at 0 24.7 4.2 color #8b98a7

# --- Brustpanzer ---
bone armorBody pivot 0 24 0
  cube leder_wams size 8.4 11 4.6 at 0 12.7 0 color #694127
  cube stahl_brust size 8.2 6.4 1.6 at 0 17.2 -2.6 color #8b98a7
  cube stahl_bauch size 6.4 3.6 1.5 at 0 14.1 -2.4 color #8b98a7
  cube stahl_ruecken size 7.8 8.8 1.2 at 0 14.8 2.5 color #8b98a7
  cube gold_kragen size 6.8 1.1 5.4 at 0 23.05 0 color #d49324
  cube gold_fassung size 3.2 3.2 1 at 0 18.9 -3.3 color #d49324
  cube kristall_herz size 2 2 1 at 0 19.5 -3.7 color #8450d8
  cube leder_guertel size 8.8 1.6 5.4 at 0 12.4 0 color #4d2e1c
  cube gold_schnalle size 2.4 2 1 at 0 12.2 -2.65 color #d49324
bone umhang parent armorBody pivot 0 23 3.6 rotate -5 0 0
  cube stoff_umhang size 8 17.5 1 at 0 6 3.9 color #7d1f33

# --- Arme: zwei Schulterplatten, Armschiene mit Stulpe ---
bone armorRightArm pivot 5 22 0
  cube leder_aermel size 4.4 6 4.4 at 6.05 17 0 color #694127
  cube stahl_schulter size 5.2 2.6 5.4 at 6.65 22 0 color #8b98a7
  cube gold_saum size 5.6 1 5.8 at 6.75 21.3 0 color #d49324
  cube stahl_schulter2 size 4.7 2.2 4.9 at 6.4 19.4 0 color #8b98a7
  cube stahl_schiene size 4.8 4.6 4.8 at 6.1 13 0 color #8b98a7
  cube gold_stulpe size 5.3 1 5.3 at 6.15 17.3 0 color #d49324
mirror armorRightArm -> armorLeftArm

# --- Beine ---
bone armorRightLeg pivot 2 12 0
  cube leder_hose size 4 7.9 4.3 at 2.15 4.7 0 color #694127
  cube stahl_schurz size 3.4 3.4 1.2 at 2.1 8 -2.05 color #8b98a7
  cube stahl_seite size 1 4.6 3.8 at 4.2 7.8 0 color #8b98a7
  cube gold_knie size 2.8 2 1.2 at 2.1 5.7 -2.5 color #d49324
mirror armorRightLeg -> armorLeftLeg

# --- Stiefel ---
bone armorRightBoot pivot 2 12 0
  cube stahl_schaft size 4.2 5 4.7 at 2.15 -0.2 0 color #8b98a7
  cube stahl_kappe size 4 2 2 at 2.15 -0.1 -2.9 color #8b98a7
  cube gold_rand size 4.5 1 5 at 2.27 4.3 0 color #d49324
mirror armorRightBoot -> armorLeftBoot

# Gehen zum Prüfen: Sticht etwas durch? (Im Spiel bewegt Minecraft die Rüstung selbst.)
anim walk length 1 loop
  swing figur_arm_r rot x 35
  swing armorRightArm rot x 35
  swing figur_arm_l rot x 35 phase 0.5
  swing armorLeftArm rot x 35 phase 0.5
  swing figur_bein_r rot x 32 phase 0.5
  swing armorRightLeg rot x 32 phase 0.5
  swing armorRightBoot rot x 32 phase 0.5
  swing figur_bein_l rot x 32
  swing armorLeftLeg rot x 32
  swing armorLeftBoot rot x 32
  swing umhang rot x 4 offset -12
