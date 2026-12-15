# Living Fox v2 – Fuchs der Living-Fraktion für UMR
# Moos, Spross und Leuchtpilz auf dem Rücken, Wurzelringe an den Vorderbeinen, leuchtende Augen.
# Mob schaut nach -z, rechte Seite = +x. Clips für UmrBlockbenchMob: idle, walk, attack, hurt, death.

model living_fox
texture 64x64
style noise 0.1 edge 0.2 shade 0.35 density 2 fur 0.6

# --- Rumpf -------------------------------------------------------------
bone body pivot 0 9 0
  cube chest size 6 6 5 from -3 6.5 -7
  cube belly size 5 5.5 5 from -2.5 7 -2
  cube fluff size 4 3 1 from -2 6 -7.5
  paint body #d4691f
  paint body.fluff #f2e6d0
  paint body.chest bottom #f2e6d0
  paint body.belly bottom #f2e6d0
  mark body.chest top 2 0 2 5 #a84a14       # dunkler Rückenstreifen
  mark body.belly top 1.5 0 2 5 #a84a14

bone hips parent body pivot 0 10 3
  cube hips size 6 6 5 from -3 6.5 3
  cube tail_collar size 4 3.5 1.5 from -2 8.5 7.5        # Fellkragen verdeckt den Schwanzansatz
  paint hips #d4691f
  paint hips.hips bottom #f2e6d0
  mark hips.hips top 2 0 2 5 #a84a14
  paint hips.tail_collar #c45d18

# --- Kopf --------------------------------------------------------------
bone head parent body pivot 0 11.5 -7
  cube neck size 4 4 3 from -2 9 -9
  cube skull size 6 5 5 from -3 10 -13
  cube right_cheek size 1 2 3 from 3 10 -12
  cube left_cheek size 1 2 3 from -4 10 -12
  cube snout size 3 2 4 from -1.5 10 -17
  cube nose size 2 1 1 from -1 10.75 -17.5
  paint head #d4691f
  paint head.right_cheek #f2e6d0
  paint head.left_cheek #f2e6d0
  paint head.snout #f2e6d0
  paint head.nose #141010
  paint head.neck front bottom #f2e6d0
  # Augen: Brauenlinie, leuchtende Iris mit Verlauf, Schlitzpupille, Glanzpunkt, Tränenstreifen
  mark head.skull front 0.5 1 2 0.5 #2a1d16          # Braue rechts
  mark head.skull front 3.5 1 2 0.5 #2a1d16          # Braue links
  mark head.skull front 0.5 1.5 2 1 #b8ff4a glow     # Iris rechts
  mark head.skull front 3.5 1.5 2 1 #b8ff4a glow     # Iris links
  mark head.skull front 0.5 2 2 0.5 #7fcc2a glow     # unten dunkler
  mark head.skull front 3.5 2 2 0.5 #7fcc2a glow
  mark head.skull front 1.5 1.5 0.5 1 #0c100a        # Schlitzpupille
  mark head.skull front 4 1.5 0.5 1 #0c100a
  mark head.skull front 0.5 1.5 0.5 0.5 #f4ffd8 glow # Glanzpunkt
  mark head.skull front 5 1.5 0.5 0.5 #f4ffd8 glow
  mark head.skull front 2 2.5 0.5 1.5 #8a3a10        # Tränenstreifen
  mark head.skull front 3.5 2.5 0.5 1.5 #8a3a10

bone jaw parent head pivot 0 10 -13
  cube jaw size 3 1 3 from -1.5 9 -16
  paint jaw #f2e6d0

bone right_ear parent head pivot 2 15 -10 rotate -10 0 -12
  cube base size 3 2 1 from 0.5 15 -10.5
  cube mid size 2 1 1 from 1 17 -10.5
  cube tip size 1 1 1 from 1.5 18 -10.5
  paint right_ear #d4691f
  paint right_ear.base back #2a1d16                 # Ohr-Rückseite dunkel
  paint right_ear.mid back #2a1d16
  paint right_ear.tip #1f1612
  mark right_ear.base front 1 0.5 1 1.5 #f2e6d0      # Innenohr
  mark right_ear.mid front 0.5 0 1 1 #f2e6d0
mirror right_ear -> left_ear

# --- Schwanz: 4 Glieder, Wurzel steckt in der Hüfte (keine Lücke) ---------
bone tail1 parent hips pivot 0 12 8 rotate 30 0 0
  cube t1 size 3 3 4 from -1.5 9 7
  paint tail1 #d4691f

bone tail2 parent tail1 pivot 0 10.5 11
  cube t2 size 4 4 4 from -2 8.5 11
  paint tail2 #d4691f

bone tail3 parent tail2 pivot 0 10.5 15
  cube t3 size 4 4 3 from -2 8.5 15
  paint tail3 #c45d18

bone tail_tip parent tail3 pivot 0 10.5 18
  cube tip size 3 3 3 from -1.5 9 18
  paint tail_tip #f2e6d0

# --- Living: Moos, Spross, Leuchtpilz -----------------------------------
bone moss parent body pivot 0 12 -1.5
  cube shoulder_moss size 4 1 5 from -2 12 -4
  cube hip_moss size 3 1 3 from -1.5 12 4
  paint moss #4f8f3a

bone mushrooms parent moss pivot 0.5 13 5
  cube stem size 1 2 1 from 0.5 13 4.5
  cube cap size 3 1 3 from -0.5 15 3.5
  cube cap_top size 2 1 2 from 0 16 4
  cube small_stem size 1 1 1 from -1.5 13 5.5
  cube small_cap size 2 1 2 from -2 14 5
  paint mushrooms.stem #e8e0c8
  paint mushrooms.small_stem #e8e0c8
  paint mushrooms.cap #2f9e7a
  paint mushrooms.cap_top #36b88c
  paint mushrooms.small_cap #2f9e7a
  paint mushrooms.cap bottom #9dffd6 glow             # leuchtende Lamellen
  paint mushrooms.small_cap bottom #9dffd6 glow
  mark mushrooms.cap top 0.5 0.5 0.5 0.5 #c8ffe8 glow  # leuchtende Punkte
  mark mushrooms.cap top 2 2 0.5 0.5 #c8ffe8 glow
  mark mushrooms.cap top 2 0.5 0.5 0.5 #c8ffe8 glow
  mark mushrooms.cap_top top 0.5 1 0.5 0.5 #c8ffe8 glow
  mark mushrooms.cap_top top 1.5 0.5 0.5 0.5 #c8ffe8 glow
  mark mushrooms.small_cap top 1 0.5 0.5 0.5 #c8ffe8 glow
  mark mushrooms.cap front 0 0 3 1 #26806a
  mark mushrooms.cap front 1 0 1 1 #c8ffe8 glow

bone sprout parent moss pivot 0 13 -1.5
  cube stem size 1 3 1 from -0.5 13 -2
  cube leaf size 3 1 2 from -1.5 15.5 -2.5
  paint sprout.stem #3d6b2a
  paint sprout.leaf #a6ff5c glow

# --- Vorderbeine (mit Wurzelring) ------------------------------------
bone front_right_leg parent body pivot 1.75 7.5 -5
  cube upper size 2 4 2 from 0.75 4 -6
  paint front_right_leg #d4691f

bone front_right_lower parent front_right_leg pivot 1.75 4 -5
  cube lower size 2 3 2 from 0.75 1 -6
  cube root_ring size 2 1 2 from 0.75 2.5 -6 inflate 0.25
  paint front_right_lower #1f1612
  paint front_right_lower.root_ring #6b4a2a

bone front_right_paw parent front_right_lower pivot 1.75 1 -5
  cube paw size 2 1 3 from 0.75 0 -7
  paint front_right_paw #1f1612
mirror front_right_leg -> front_left_leg
mirror front_right_lower -> front_left_lower
mirror front_right_paw -> front_left_paw

# --- Hinterbeine ------------------------------------------------------
bone back_right_leg parent hips pivot 1.5 8 5.5
  cube thigh size 2.5 4 4 from 0.25 5 3.5
  paint back_right_leg #d4691f

bone back_right_lower parent back_right_leg pivot 1.5 5 6
  cube lower size 2 4 2 from 0.5 1 5
  paint back_right_lower #1f1612

bone back_right_paw parent back_right_lower pivot 1.5 1 6
  cube paw size 2 1 3 from 0.5 0 4
  paint back_right_paw #1f1612
mirror back_right_leg -> back_left_leg
mirror back_right_lower -> back_left_lower
mirror back_right_paw -> back_left_paw

# --- Animationen ------------------------------------------------------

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
  swing tail_tip rot y 12 phase 0.3
  swing head rot x 3 phase 0.25
  swing hips rot x 2 phase 0.5
  swing body pos y 0.3 phase 0.25

anim idle length 3 loop
  swing tail1 rot y 10
  swing tail2 rot y 12 phase 0.1
  swing tail3 rot y 14 phase 0.2
  swing tail_tip rot y 14 phase 0.3
  swing head rot y 10
  swing right_ear rot z 6
  swing left_ear rot z -6 phase 0.3
  swing sprout rot z 6
  swing mushrooms rot z 4 phase 0.5
  swing body scale y 0.015 offset 1

anim attack length 0.6
  key body pos 0 0 0 0
  key body pos 0.25 0 3 -3 ease easeOutQuad
  key body pos 0.5 0 0 -1 ease easeInQuad
  key body pos 0.6 0 0 0
  key body rot 0 0 0 0
  key body rot 0.25 15 0 0 ease easeOutQuad
  key body rot 0.5 -8 0 0 ease easeInQuad
  key body rot 0.6 0 0 0
  key head rot 0 0 0 0
  key head rot 0.4 20 0 0 ease easeInQuad
  key head rot 0.6 0 0 0 ease easeOutSine
  key jaw rot 0 0 0 0
  key jaw rot 0.3 25 0 0 ease easeOutQuad
  key jaw rot 0.42 0 0 0 ease easeInQuad
  key jaw rot 0.6 0 0 0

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
  key body pos 0.8 0 -3 0 ease easeInQuad
  key body pos 1 0 -3 0
  key head rot 0 0 0 0
  key head rot 1 15 0 0 ease easeOutSine
