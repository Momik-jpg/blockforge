# Living Fox v10 – Fuchs der Living-Fraktion für UMR
# Keilförmiger Kopf, tiefe Brust und schlanke Taille, buschiger Schwanz mit dunklem Band,
# schlanke Beine mit Wurzelringen, Moos das an den Seiten herunterwächst, grüne Leuchtpilze.
# Mob schaut nach -z, rechte Seite = +x.
# Clips: idle, walk, run, sit, sniff, stretch, attack (Mäusesprung), hurt, death, sleep.

model living_fox
texture 64x64
style noise 0.02 edge 0.2 shade 0.3 density 4 fur 0.5 hue 8

# --- Rumpf: tiefe Brust, schlanke Taille, Hüfte -----------------------------
bone body pivot 0 11 0
  cube chest size 7 7 5 from -3.5 7 -7
  cube waist size 5 4.5 5 from -2.5 9.5 -2
  cube bib size 3.5 4.5 1 from -1.75 7.5 -7.75
  paint body #d4691f
  paint body.bib #f2e6d0
  paint body.chest bottom #f2e6d0
  paint body.waist bottom #f2e6d0
  mark body.chest top 2 0 3 5 #a84a14           # dunkler Rücken
  mark body.waist top 1.5 0 2 5 #a84a14
  mark body.chest +x 0 5 5 2 #e8d2b0             # heller Bauch an den Seiten
  mark body.chest -x 0 5 5 2 #e8d2b0
  mark body.waist +x 0 3.5 5 1 #e8d2b0
  mark body.waist -x 0 3.5 5 1 #e8d2b0
  mark body.chest +x 0 0 5 1 #b8551a             # oben dunkler
  mark body.chest -x 0 0 5 1 #b8551a

bone hips parent body pivot 0 11 3
  cube hips size 6 6 5 from -3 8 3
  cube tail_collar size 4.5 4 1.5 from -2.25 9.25 7.5
  paint hips #d4691f
  paint hips.hips bottom #f2e6d0
  paint hips.tail_collar #c45d18
  mark hips.hips top 1.5 0 3 5 #a84a14
  mark hips.hips +x 0 0 5 1 #b8551a
  mark hips.hips -x 0 0 5 1 #b8551a

# --- Kopf: Keil aus Hinterkopf, Wangenbüschel, Gesicht, Schnauze ---------
# Hals als eigener Bone: bleibt am Körper, der Kopf dreht sich darauf.
# Der Nacken ist ein schräger Teil: vom Hinterkopf fällt die Linie zu den Schultern ab.
bone neck parent body pivot 0 13.5 -7.5
  cube neck size 5 4.5 4.5 from -2.5 11 -10.5
  paint neck #d4691f
  paint neck.neck front bottom #f2e6d0             # weisse Kehle bis zur Brust

bone scruff parent neck pivot 0 16 -9.5 rotate 30 0 0
  cube scruff size 4.75 2.5 7.5 from -2.375 14.5 -10
  paint scruff #c45d18
  mark scruff.scruff top 1.375 0 2 7.5 #a84a14       # Rückenstrich läuft über den Nacken

bone head parent neck pivot 0 14 -9.5
  cube skull size 6 5 4.5 from -3 13.5 -13
  cube cheek_r size 1 2 2.5 from 2.5 13 -12.5
  cube cheek_l size 1 2 2.5 from -3.5 13 -12.5
  cube muzzle size 3 2.25 4.5 from -1.5 13.25 -17
  cube nose size 1.5 1 1 from -0.75 14.75 -17.75
  paint head #d4691f
  paint head.cheek_r bottom #f2e6d0                  # Wangenbüschel: oben orange, unten weiss
  mark head.cheek_r +x 0 1 2.5 1 #f2e6d0
  mark head.cheek_r -x 0 1 2.5 1 #f2e6d0
  mark head.cheek_r front 0 1 1 1 #f2e6d0
  paint head.cheek_l bottom #f2e6d0
  mark head.cheek_l +x 0 1 2.5 1 #f2e6d0
  mark head.cheek_l -x 0 1 2.5 1 #f2e6d0
  mark head.cheek_l front 0 1 1 1 #f2e6d0
  paint head.muzzle bottom #f2e6d0
  paint head.nose #141010
  # Schnauze oben orange, unten weiss, dunkler Nasenrücken und dunkler Streifen vom Auge
  mark head.muzzle +x 0 1.25 4.5 1 #f2e6d0
  mark head.muzzle -x 0 1.25 4.5 1 #f2e6d0
  mark head.muzzle front 0 1.25 3 1 #f2e6d0
  mark head.muzzle top 1 0 1 4.5 #b8551a
  mark head.muzzle +x 2.5 0.75 2 0.25 #3a1a0c
  mark head.muzzle -x 0 0.75 2 0.25 #3a1a0c
  mark head.skull top 2 0 2 4.5 #a84a14             # Rückenstrich beginnt auf dem Kopf
  mark head.skull front 0 3.25 1.5 1.75 #f2e6d0      # weisse Wangen unter den Augen
  mark head.skull front 4.5 3.25 1.5 1.75 #f2e6d0
  # Augen nach Pixel-Art-Regeln: Stirn darüber, kein Ring, dunkle Lidlinie oben, Pupille zur Nase,
  # Glanzpunkt bei beiden Augen auf derselben Seite, Mandelform durch abgeschnittene Ecke
  # linkes Auge im Bild (aussen = links, Nase = rechts), rechtes gespiegelt
  mark head.skull front 0.75 1.25 1.75 1.25 #cdf562 glow # Iris
  mark head.skull front 3.5 1.25 1.75 1.25 #cdf562 glow
  mark head.skull front 0.75 2 1.75 0.5 #86c832 glow    # untere Iris satter
  mark head.skull front 3.5 2 1.75 0.5 #86c832 glow
  mark head.skull front 0.75 1 1.5 0.25 #4a2412          # Lidlinie, innen eine Stufe tiefer
  mark head.skull front 3.75 1 1.5 0.25 #4a2412
  mark head.skull front 2.25 1.25 0.25 0.25 #4a2412
  mark head.skull front 3.5 1.25 0.25 0.25 #4a2412
  mark head.skull front 0.75 2.25 0.5 0.25 #d4691f       # Mandelform: aussen unten abgeschnitten
  mark head.skull front 4.75 2.25 0.5 0.25 #d4691f
  mark head.skull front 1.75 1.25 0.25 1.25 #0a0d08      # Schlitzpupille, zur Nase versetzt
  mark head.skull front 4 1.25 0.25 1.25 #0a0d08
  mark head.skull front 2 1.5 0.25 0.5 #ffffff glow      # Glanzpunkt, bei beiden rechts der Pupille
  mark head.skull front 4.25 1.5 0.5 0.25 #ffffff glow
  mark head.skull front 4.25 1.75 0.25 0.25 #ffffff glow
  mark head.skull front 2.25 2.5 0.25 0.5 #2a1610        # dunkle Tränenmarke am inneren Winkel
  mark head.skull front 3.5 2.5 0.25 0.5 #2a1610

bone jaw parent head pivot 0 13.5 -13
  cube jaw size 2.5 1 3.5 from -1.25 12.75 -16.5
  paint jaw #f2e6d0

bone right_ear parent head pivot 2 18 -10.5 rotate -8 0 -12
  cube base size 3.5 1.5 1.5 from 0.25 18 -11.25
  cube mid size 2.5 1.75 1.25 from 0.75 19.25 -11.125
  cube tip size 1.5 1.25 1 from 1.25 20.75 -11
  paint right_ear #d4691f
  paint right_ear.base back #2a1d16
  paint right_ear.mid back #2a1d16
  paint right_ear.tip #1f1612
  mark right_ear.base front 1.25 0.25 1 1.25 #e6cdb4      # Innenohr schmal und warm
  mark right_ear.mid front 0.75 0 1 1.5 #e6cdb4
mirror right_ear -> left_ear

# --- Schwanz: buschige Lunte mit Bogen nach oben, heller Unterseite, dunklem Band
bone tail1 parent hips pivot 0 13 8 rotate 25 0 0
  cube t1 size 4 4 4.5 from -2 9.5 6.5
  paint tail1 #d4691f
  mark tail1.t1 top 1.5 0 1 4.5 #a84a14

bone tail2 parent tail1 pivot 0 11.5 11 rotate -8 0 0
  cube t2 size 5.5 5 5 from -2.75 9 10
  paint tail2 #d4691f
  paint tail2.t2 bottom #e8d2b0
  mark tail2.t2 top 1 0 3 4 #b8551a

bone tail3 parent tail2 pivot 0 11.5 15 rotate -10 0 0
  cube t3 size 4.5 4.5 4 from -2.25 9.25 14
  paint tail3 #c45d18
  paint tail3.t3 bottom #e8d2b0
  mark tail3.t3 top 1 0 3 3 #a84a14

bone tail_band parent tail3 pivot 0 11.5 18 rotate -8 0 0
  cube band size 4 4 3 from -2 9.5 17
  paint tail_band #5a2a10

bone tail_tip parent tail_band pivot 0 11.5 20 rotate -6 0 0
  cube tip size 3.5 3.5 2.5 from -1.75 9.75 19.5
  cube tip_end size 2 2 1.5 from -1 10.5 22
  paint tail_tip #f2e6d0

# --- Living: Moos wächst an den Seiten herunter, Spross, grüne Leuchtpilze --
bone moss parent body pivot 0 13.5 -1
  cube shoulder_moss size 5 1 4 from -2.5 14 -6
  cube shoulder_drape size 1 1.75 1.5 from 3 12 -5.5
  cube shoulder_drape2 size 1 1 1.5 from 3 12.75 -4
  cube hip_moss size 3 1 3 from -1.5 14 4
  cube hip_drape size 1 1.75 1.5 from -3.5 12 4.5
  cube hip_drape2 size 1 1 1 from -3.5 12.75 6
  paint moss #4f8f3a
  mark moss.shoulder_moss top 0 0 1 1 #3a6e2a
  mark moss.shoulder_moss top 3.5 2.5 1 1 #3a6e2a
  mark moss.shoulder_moss top 4 0.5 0.5 0.5 #f4f0c0          # kleine Blüte
  mark moss.shoulder_moss top 0.5 3 0.5 0.5 #f4f0c0
  mark moss.shoulder_drape +x 0 0.75 1.5 1 #3a6e2a
  mark moss.hip_drape -x 0 0.75 1.5 1 #3a6e2a

bone mushrooms parent moss pivot 0.5 15 5
  cube stem size 1 2 1 from 0.5 15 4.5
  cube cap size 3 1 3 from -0.5 17 3.5
  cube cap_top size 2 1 2 from 0 18 4
  cube small_stem size 1 1 1 from -1.5 15 5.5
  cube small_cap size 2 1 2 from -2 16 5
  paint mushrooms.stem #e8e0c8
  paint mushrooms.small_stem #e8e0c8
  paint mushrooms.cap #5fae3a
  paint mushrooms.cap_top #77c64a
  paint mushrooms.small_cap #5fae3a
  paint mushrooms.cap bottom #c8ff7a glow
  paint mushrooms.small_cap bottom #c8ff7a glow
  mark mushrooms.cap top 0.5 0.5 0.5 0.5 #e8ffb0 glow
  mark mushrooms.cap top 2 2 0.5 0.5 #e8ffb0 glow
  mark mushrooms.cap top 2 0.5 0.5 0.5 #e8ffb0 glow
  mark mushrooms.cap_top top 0.5 1 0.5 0.5 #e8ffb0 glow
  mark mushrooms.cap_top top 1.5 0.5 0.5 0.5 #e8ffb0 glow
  mark mushrooms.small_cap top 1 0.5 0.5 0.5 #e8ffb0 glow
  mark mushrooms.cap front 0 0 3 1 #4a8a2a
  mark mushrooms.cap front 1 0 1 1 #e8ffb0 glow

bone sprout parent moss pivot 0 15 -4
  cube stem size 1 3 1 from -0.5 15 -4.5
  cube leaf_a size 2 1 1.5 from 0 17.5 -5.25 rotate 0 0 25 pivot 0 18 -4.5
  cube leaf_b size 2 1 1.5 from -2 17.5 -5.25 rotate 0 0 -25 pivot 0 18 -4.5
  paint sprout.stem #3d6b2a
  paint sprout.leaf_a #a6ff5c glow
  paint sprout.leaf_b #a6ff5c glow
  paint sprout.leaf_a bottom #6fcf3a
  paint sprout.leaf_b bottom #6fcf3a

# --- Vorderbeine: schlank, mit Wurzelring -------------------------------
bone front_right_leg parent body pivot 2 9.5 -5
  cube upper size 1.5 5 1.5 from 1.25 5 -5.75
  paint front_right_leg #d4691f

bone front_right_lower parent front_right_leg pivot 2 5 -5
  cube lower size 1.5 4 1.5 from 1.25 1 -5.75
  cube root_ring size 1.5 1 1.5 from 1.25 3 -5.75 inflate 0.25
  paint front_right_lower #1f1612
  paint front_right_lower.root_ring #6b4a2a

bone front_right_paw parent front_right_lower pivot 2 1 -5
  cube paw size 1.5 1 2.5 from 1.25 0 -6.75
  paint front_right_paw #1f1612
mirror front_right_leg -> front_left_leg
mirror front_right_lower -> front_left_lower
mirror front_right_paw -> front_left_paw

# --- Hinterbeine: Oberschenkel in der Hüfte, schlanker Unterschenkel ------
bone back_right_leg parent hips pivot 1.5 9.5 5.25
  cube thigh size 2.5 4.5 3.5 from 0.25 6 3.5
  paint back_right_leg #d4691f

bone back_right_lower parent back_right_leg pivot 1.5 6 5.5
  cube lower size 1.5 5 1.5 from 0.75 1 4.75
  paint back_right_lower #1f1612

bone back_right_paw parent back_right_lower pivot 1.5 1 5.5
  cube paw size 1.5 1 2.5 from 0.75 0 3.75
  paint back_right_paw #1f1612
mirror back_right_leg -> back_left_leg
mirror back_right_lower -> back_left_lower
mirror back_right_paw -> back_left_paw

# --- Animationen ---------------------------------------------------------

anim walk length 0.8 loop
  swing front_right_leg rot x 24
  swing front_right_lower rot x 14 phase 0.25
  swing back_left_leg rot x 24
  swing back_left_lower rot x 14 phase 0.25
  swing front_left_leg rot x 24 phase 0.5
  swing front_left_lower rot x 14 phase 0.75
  swing back_right_leg rot x 24 phase 0.5
  swing back_right_lower rot x 14 phase 0.75
  swing tail1 rot y 8
  swing tail2 rot y 10 phase 0.1
  swing tail3 rot y 12 phase 0.2
  swing tail_band rot y 12 phase 0.25
  swing tail_tip rot y 12 phase 0.3
  swing body pos y 0.3 phase 0.25
  swing head rot x 4 phase 0.75                    # Kopf wippt gegen den Körper
  swing hips rot x 2 phase 0.5

anim idle length 3 loop
  swing tail1 rot y 10
  swing tail2 rot y 12 phase 0.1
  swing tail3 rot y 14 phase 0.2
  swing tail_band rot y 14 phase 0.25
  swing tail_tip rot y 14 phase 0.3
  swing head rot y 10
  swing right_ear rot z 6
  swing left_ear rot z -6 phase 0.3
  swing sprout rot z 6
  swing mushrooms rot z 4 phase 0.5
  swing body scale y 0.015 offset 1

# Mäusesprung: ducken, hoch springen, mit der Nase voran nach unten stossen
anim attack length 1
  key body pos 0 0 0 0
  key body pos 0.2 0 -0.5 1 ease easeOutQuad
  key body pos 0.5 0 7 -4 ease easeOutQuad
  key body pos 0.75 0 2 -6 ease easeInQuad
  key body pos 1 0 0 0 ease easeInOutSine
  key body rot 0 0 0 0
  key body rot 0.2 -4 0 0 ease easeOutQuad
  key body rot 0.5 -20 0 0 ease easeInOutSine
  key body rot 0.75 -30 0 0 ease easeInQuad
  key body rot 1 0 0 0 ease easeInOutSine
  key front_right_leg rot 0 0 0 0
  key front_right_leg rot 0.5 30 0 0
  key front_right_leg rot 1 0 0 0
  key front_left_leg rot 0 0 0 0
  key front_left_leg rot 0.5 30 0 0
  key front_left_leg rot 1 0 0 0
  key back_right_leg rot 0 0 0 0
  key back_right_leg rot 0.5 -30 0 0
  key back_right_leg rot 1 0 0 0
  key back_left_leg rot 0 0 0 0
  key back_left_leg rot 0.5 -30 0 0
  key back_left_leg rot 1 0 0 0
  key jaw rot 0 0 0 0
  key jaw rot 0.6 20 0 0 ease easeOutQuad
  key jaw rot 0.8 0 0 0 ease easeInQuad
  key jaw rot 1 0 0 0
  key tail1 rot 0 0 0 0
  key tail1 rot 0.5 -25 0 0 ease easeOutQuad
  key tail1 rot 1 0 0 0

anim hurt length 0.3
  key body rot 0 0 0 0
  key body rot 0.1 0 0 8 ease easeOutQuad
  key body rot 0.3 0 0 0 ease easeInOutSine
  key head rot 0 0 0 0
  key head rot 0.1 -15 0 0 ease easeOutQuad
  key head rot 0.3 0 0 0
  key right_ear rot 0 0 0 0
  key right_ear rot 0.1 -25 0 0
  key right_ear rot 0.3 0 0 0
  key left_ear rot 0 0 0 0
  key left_ear rot 0.1 -25 0 0
  key left_ear rot 0.3 0 0 0

anim death length 1 hold
  key body rot 0 0 0 0
  key body rot 0.6 0 0 90 ease easeInQuad
  key body rot 1 0 0 90
  key body pos 0 0 0 0
  key body pos 0.6 0 0 0
  key body pos 0.8 0 -4 0 ease easeInQuad
  key body pos 1 0 -4 0
  key head rot 0 0 0 0
  key head rot 1 15 0 0 ease easeOutSine

# Schlafen: hinlegen, Beine einklappen, Kopf auf die Pfoten, Schwanz um den Körper
anim sleep length 4 loop
  key body pos 0 0 -5.5 0
  key body pos 4 0 -5.5 0
  key front_right_leg rot 0 80 0 0
  key front_right_leg rot 4 80 0 0
  key front_left_leg rot 0 80 0 0
  key front_left_leg rot 4 80 0 0
  key back_right_leg rot 0 -70 0 0
  key back_right_leg rot 4 -70 0 0
  key back_left_leg rot 0 -70 0 0
  key back_left_leg rot 4 -70 0 0
  key head rot 0 8 20 0
  key head rot 4 8 20 0
  key tail1 rot 0 -35 45 0
  key tail1 rot 4 -35 45 0
  key tail2 rot 0 0 30 0
  key tail2 rot 4 0 30 0
  key tail3 rot 0 0 25 0
  key tail3 rot 4 0 25 0
  swing body scale y 0.02 offset 1

# Rennen: gestreckter Galopp, Schwanz flach nach hinten
anim run length 0.45 loop
  swing front_right_leg rot x 40
  swing front_left_leg rot x 40 phase 0.1
  swing front_right_lower rot x 25 phase 0.25
  swing front_left_lower rot x 25 phase 0.35
  swing back_right_leg rot x 40 phase 0.5
  swing back_left_leg rot x 40 phase 0.6
  swing back_right_lower rot x 25 phase 0.75
  swing back_left_lower rot x 25 phase 0.85
  swing body rot x 4
  swing body pos y 0.6 phase 0.25
  swing head rot x 5 phase 0.5
  swing tail1 rot x 6 offset -12
  swing tail2 rot x 6 phase 0.15
  swing tail3 rot x 6 phase 0.3
  swing right_ear rot x 4 offset -15
  swing left_ear rot x 4 offset -15

# Sitzen: Hinterteil runter, Vorderbeine gerade, Schwanz wedelt langsam
anim sit length 3 loop
  key body rot 0 30 0 0
  key body rot 3 30 0 0
  key body pos 0 0 0.5 0
  key body pos 3 0 0.5 0
  key front_right_leg rot 0 -30 0 0
  key front_right_leg rot 3 -30 0 0
  key front_left_leg rot 0 -30 0 0
  key front_left_leg rot 3 -30 0 0
  key back_right_leg rot 0 45 0 0
  key back_right_leg rot 3 45 0 0
  key back_left_leg rot 0 45 0 0
  key back_left_leg rot 3 45 0 0
  key back_right_lower rot 0 -85 0 0
  key back_right_lower rot 3 -85 0 0
  key back_left_lower rot 0 -85 0 0
  key back_left_lower rot 3 -85 0 0
  key back_right_paw rot 0 10 0 0
  key back_right_paw rot 3 10 0 0
  key back_left_paw rot 0 10 0 0
  key back_left_paw rot 3 10 0 0
  key head rot 0 -25 0 0
  key head rot 3 -25 0 0
  key tail1 rot 0 -35 0 0
  key tail1 rot 3 -35 0 0
  swing tail2 rot y 12
  swing tail3 rot y 10 phase 0.1
  swing right_ear rot z 5
  swing left_ear rot z -5 phase 0.4

# Schnüffeln: Nase zum Boden, kurze Kopfstösse, Ohren nach vorne
anim sniff length 2 loop
  key head rot 0 20 0 0
  key head rot 0.3 26 -8 0 ease easeInOutSine
  key head rot 0.6 22 0 0 ease easeInOutSine
  key head rot 0.9 26 8 0 ease easeInOutSine
  key head rot 1.4 20 0 0 ease easeInOutSine
  key head rot 2 20 0 0
  key jaw rot 0 0 0 0
  key jaw rot 0.35 4 0 0
  key jaw rot 0.5 0 0 0
  key jaw rot 2 0 0 0
  swing right_ear rot x 8
  swing left_ear rot x 8 phase 0.2
  swing tail1 rot y 6

# Strecken: Vorderkörper runter, Hinterteil hoch, dann zurück
anim stretch length 2
  key body rot 0 0 0 0
  key body rot 0.6 -15 0 0 ease easeInOutSine
  key body rot 1.4 -15 0 0
  key body rot 2 0 0 0 ease easeInOutSine
  key body pos 0 0 0 0
  key body pos 0.6 0 0.5 0 ease easeInOutSine
  key body pos 1.4 0 0.5 0
  key body pos 2 0 0 0 ease easeInOutSine
  key front_right_leg rot 0 0 0 0
  key front_right_leg rot 0.6 40 0 0 ease easeInOutSine
  key front_right_leg rot 1.4 40 0 0
  key front_right_leg rot 2 0 0 0 ease easeInOutSine
  key front_left_leg rot 0 0 0 0
  key front_left_leg rot 0.6 40 0 0 ease easeInOutSine
  key front_left_leg rot 1.4 40 0 0
  key front_left_leg rot 2 0 0 0 ease easeInOutSine
  key back_right_leg rot 0 0 0 0
  key back_right_leg rot 0.6 15 0 0 ease easeInOutSine
  key back_right_leg rot 1.4 15 0 0
  key back_right_leg rot 2 0 0 0 ease easeInOutSine
  key back_left_leg rot 0 0 0 0
  key back_left_leg rot 0.6 15 0 0 ease easeInOutSine
  key back_left_leg rot 1.4 15 0 0
  key back_left_leg rot 2 0 0 0 ease easeInOutSine
  key head rot 0 0 0 0
  key head rot 0.6 -10 0 0
  key head rot 0.9 -20 0 0
  key jaw rot 0 0 0 0
  key jaw rot 0.7 0 0 0
  key jaw rot 1 25 0 0 ease easeOutQuad
  key jaw rot 1.3 0 0 0 ease easeInQuad
  key jaw rot 2 0 0 0
  key head rot 2 0 0 0 ease easeInOutSine
  key tail1 rot 0 0 0 0
  key tail1 rot 0.6 -20 0 0
  key tail1 rot 1.4 -20 0 0
  key tail1 rot 2 0 0 0
