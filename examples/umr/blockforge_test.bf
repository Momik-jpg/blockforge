# Vorlage: Zweibeiner (Mensch, Zombie, Golem …).
# Koordinaten wie in Blockbench (Pixel, Y oben). front = -z.
# Der Mob schaut nach -z, seine rechte Seite ist +x (wie geometry.humanoid in Bedrock).

model blockforge_test
texture 64x64
style noise 0.12 edge 0.3

bone body pivot 0 12 0
  cube torso size 8 12 4 at 0 12 0
  paint body #3a7d8c                         # Hemd

bone head parent body pivot 0 24 0
  cube skull size 8 8 8 above body.torso
  cube snout size 4 3 2 on head.skull front align bottom
  paint head #c9a27a                         # Haut
  paint head.skull top back +x -x #4a3020    # Haare
  paint head.snout #b08560

bone right_arm parent body pivot 6 22 0
  cube arm size 4 12 4 on body.torso +x align top
  paint right_arm #c9a27a
  paint right_arm.arm top #3a7d8c            # Ärmel-Ansatz
mirror right_arm -> left_arm                 # Farben werden mitgespiegelt

bone right_leg parent body pivot 2 12 0
  cube leg size 4 12 4 below body.torso align +x
  paint right_leg #34406a                    # Hose
  paint right_leg.leg bottom #2a2a2a         # Schuhsohle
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
  key right_arm rot 0.4 160 0 -15 ease easeOutBack
  key right_arm rot 0.75 160 0 -40 ease easeInOutSine   # nach aussen winken, nicht in den Kopf
  key right_arm rot 1.1 160 0 -15 ease easeInOutSine
  key right_arm rot 1.5 160 0 -25 ease easeInOutSine
  key head rot 0 0 0 0
  key head rot 0.4 0 -15 8 ease easeOutSine

# --- Clips, die UMR (UmrBlockbenchMob) zusätzlich abspielt ---

anim attack length 0.5
  key right_arm rot 0 0 0 0
  key right_arm rot 0.15 110 0 -10 ease easeOutQuad
  key right_arm rot 0.35 20 0 -5 ease easeInQuad
  key right_arm rot 0.5 0 0 0 ease easeOutSine
  key body rot 0 0 0 0
  key body rot 0.35 -8 0 0 ease easeInQuad
  key body rot 0.5 0 0 0

anim hurt length 0.3
  key body rot 0 0 0 0
  key body rot 0.1 10 0 0 ease easeOutQuad
  key body rot 0.3 0 0 0 ease easeInOutSine
  key head rot 0 0 0 0
  key head rot 0.1 12 0 0 ease easeOutQuad
  key head rot 0.3 0 0 0

anim death length 1 hold
  key body rot 0 0 0 0
  key body rot 0.7 90 0 0 ease easeInQuad
  key body rot 1 90 0 0
  key body pos 0 0 0 0
  key body pos 0.7 0 0 0                    # erst kippen …
  key body pos 0.85 0 -8 0 ease easeInQuad  # … dann auf den Boden sinken
  key body pos 1 0 -8 0
