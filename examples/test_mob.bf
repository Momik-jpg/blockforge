# Kleiner Test-Mob für blockforge
# Koordinaten wie in Blockbench (Pixel, Y oben). front = -z.
# Der Mob schaut nach -z, seine rechte Seite ist +x (wie geometry.humanoid in Bedrock).

model test_mob
texture 64x64

bone body pivot 0 12 0
  cube torso size 8 12 4 at 0 12 0

bone head parent body pivot 0 24 0
  cube skull size 8 8 8 above body.torso
  cube snout size 4 3 2 on head.skull front align bottom

bone right_arm parent body pivot 6 22 0
  cube arm size 4 12 4 on body.torso +x align top
mirror right_arm -> left_arm

bone right_leg parent body pivot 2 12 0
  cube leg size 4 12 4 below body.torso align +x
mirror right_leg -> left_leg

# --- Animationen (Werte wie in Blockbench: Grad, Pixel) ---

anim walk length 1 loop
  swing right_arm rot x 35
  swing left_arm rot x 35 phase 0.5
  swing right_leg rot x 30 phase 0.5
  swing left_leg rot x 30
  swing body pos y 0.5 phase 0.25

anim idle length 3 loop
  swing head rot y 12
  swing body scale y 0.02 offset 1

anim wave length 1.5 hold
  key right_arm rot 0 0 0 0
  key right_arm rot 0.4 160 0 -20 ease easeOutBack
  key right_arm rot 0.75 160 0 20 ease easeInOutSine
  key right_arm rot 1.1 160 0 -20 ease easeInOutSine
  key right_arm rot 1.5 160 0 0 ease easeInOutSine
  key head rot 0 0 0 0
  key head rot 0.4 0 -15 8 ease easeOutSine
