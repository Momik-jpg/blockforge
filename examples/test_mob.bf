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
