# Vorlage: Flieger (Vogel, Fledermaus …). Mob schaut nach -z, rechts = +x.

model flyer
texture 64x64
style noise 0.12 edge 0.3 shade 1

bone body pivot 0 11 0
  cube body size 6 6 10 at 0 8 0
  paint body #6a6a80

bone head parent body pivot 0 13 -5
  cube skull size 6 6 6 on body.body front align top
  cube beak size 2 2 3 on head.skull front
  paint head #7a7a90
  paint head.beak #f0c050

bone right_wing parent body pivot 3 13 0
  cube wing size 12 1 8 on body.body +x align top
  paint right_wing #3a3a4a
mirror right_wing -> left_wing

bone tail parent body pivot 0 13 5
  cube tail size 4 1 6 on body.body back align top
  paint tail #3a3a4a

anim fly length 0.6 loop
  swing right_wing rot z 35
  swing left_wing rot z -35
  swing body pos y 0.8 phase 0.25
  swing tail rot x 6 phase 0.25

anim glide length 2 loop
  swing right_wing rot z 6
  swing left_wing rot z -6
  swing body rot z 4
