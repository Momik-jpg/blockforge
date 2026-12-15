# Living Fox – Fuchs der Living-Fraktion für UMR
# Moos auf dem Rücken, ein Spross mit leuchtendem Blatt, leuchtend grüne Augen.
# Mob schaut nach -z, rechte Seite = +x. Clips für UmrBlockbenchMob: idle, walk, attack, hurt, death.

model living_fox
texture 64x64
style noise 0.12 edge 0.3

# --- Körper ---
bone body pivot 0 9 0
  cube torso size 6 6 11 from -3 6 -5.5
  cube chest size 4 3 1 on body.torso front align bottom
  paint body #d9782d
  paint body.chest #f4ead8
  paint body.torso bottom #f4ead8

bone moss parent body pivot 0 12 0
  cube moss size 5 1 7 above body.torso
  paint moss #4f8f3a

bone sprout parent moss pivot 0 13 1
  cube stem size 1 3 1 from -0.5 13 0.5
  cube leaf size 3 1 3 from -1.5 16 -0.5
  paint sprout.stem #3d6b2a
  paint sprout.leaf #9cff6a glow

# --- Kopf ---
bone head parent body pivot 0 11 -5.5
  cube skull size 8 6 6 from -4 8 -11.5
  cube snout size 4 2 3 on head.skull front align bottom
  cube nose size 2 1 1 on head.snout front align top
  cube right_eye size 1 1 1 from 1.5 11 -12
  cube left_eye size 1 1 1 from -2.5 11 -12
  paint head #d9782d
  paint head.snout #f4ead8
  paint head.skull bottom #f4ead8
  paint head.nose #2a1d16
  paint head.right_eye #9cff6a glow
  paint head.left_eye #9cff6a glow

bone right_ear parent head pivot 3 14 -9
  cube ear size 2 3 1 from 2 14 -9.5
  paint right_ear #d9782d
  paint right_ear.ear front #2a1d16
mirror right_ear -> left_ear

# --- Schwanz ---
bone tail parent body pivot 0 10 5.5 rotate 20 0 0
  cube tail size 4 4 8 from -2 8 5.5
  paint tail #d9782d

bone tail_tip parent tail pivot 0 10 13.5
  cube tip size 4 4 3 from -2 8 13.5
  paint tail_tip #f4ead8

# --- Beine ---
bone front_right_leg parent body pivot 2 6 -4.5
  cube leg size 2 6 2 below body.torso align +x front
  paint front_right_leg #2a1d16
mirror front_right_leg -> front_left_leg

bone back_right_leg parent body pivot 2 6 4.5
  cube leg size 2 6 2 below body.torso align +x back
  paint back_right_leg #2a1d16
mirror back_right_leg -> back_left_leg

# --- Animationen ---

anim walk length 0.8 loop
  swing front_right_leg rot x 24
  swing back_left_leg rot x 24
  swing front_left_leg rot x 24 phase 0.5
  swing back_right_leg rot x 24 phase 0.5
  swing tail rot y 10
  swing tail_tip rot y 12 phase 0.15
  swing head rot x 3 phase 0.25
  swing body pos y 0.3 phase 0.25

anim idle length 3 loop
  swing tail rot y 14
  swing tail_tip rot y 16 phase 0.2
  swing head rot y 10
  swing right_ear rot z 6
  swing left_ear rot z -6 phase 0.3
  swing sprout rot z 5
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
  key head rot 0.4 25 0 0 ease easeInQuad
  key head rot 0.6 0 0 0 ease easeOutSine

anim hurt length 0.3
  key body rot 0 0 0 0
  key body rot 0.1 0 0 8 ease easeOutQuad
  key body rot 0.3 0 0 0 ease easeInOutSine
  key head rot 0 0 0 0
  key head rot 0.1 -15 0 0 ease easeOutQuad
  key head rot 0.3 0 0 0

anim death length 1 hold
  key body rot 0 0 0 0
  key body rot 0.6 0 0 90 ease easeInQuad
  key body rot 1 0 0 90
  key body pos 0 0 0 0
  key body pos 0.6 0 0 0
  key body pos 0.8 0 -3 0 ease easeInQuad
  key body pos 1 0 -3 0
