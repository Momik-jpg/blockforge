# Vorlage: Vierbeiner (Hund, Wolf, Kuh …). Mob schaut nach -z, rechts = +x.

model quadruped
texture 64x64
style noise 0.12 edge 0.3 shade 1

bone body pivot 0 10 0
  cube body size 10 8 16 at 0 10 0
  paint body #8a6a4a

bone head parent body pivot 0 16 -8
  cube skull size 8 8 7 on body.body front align top
  cube snout size 4 3 3 on head.skull front align bottom
  paint head #9a7a5a
  paint head.snout #6a4a3a

bone tail parent body pivot 0 17 8
  cube tail size 2 2 7 on body.body back align top
  paint tail #6a4a3a

bone front_right_leg parent body pivot 3 10 -6
  cube leg size 4 10 4 below body.body align +x front
  paint front_right_leg #7a5a3a
mirror front_right_leg -> front_left_leg

bone back_right_leg parent body pivot 3 10 6
  cube leg size 4 10 4 below body.body align +x back
  paint back_right_leg #7a5a3a
mirror back_right_leg -> back_left_leg

anim walk length 1 loop
  swing front_right_leg rot x 22
  swing back_left_leg rot x 22
  swing front_left_leg rot x 22 phase 0.5
  swing back_right_leg rot x 22 phase 0.5
  swing head rot x 4 phase 0.25
  swing tail rot y 10

anim idle length 3 loop
  swing head rot y 15
  swing tail rot y 20
  swing body scale y 0.015 offset 1
