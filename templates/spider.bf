# Vorlage: Spinne / Insekt mit 8 Beinen. Mob schaut nach -z, rechts = +x.

model spider
texture 64x64
style noise 0.15 edge 0.3

bone body pivot 0 7 0
  cube body size 8 6 12 at 0 4 0
  paint body #3a2e2a

bone head parent body pivot 0 8 -6
  cube head size 6 5 6 on body.body front align bottom
  paint head #4a3a34
  paint head.head front #8a1a1a

# Beine: an der Körperseite, Spitze nach unten geneigt
bone right_leg_1 parent body pivot 4 8 -5 rotate 0 0 -25
  cube leg size 12 2 2 from 4 7 -6
bone right_leg_2 parent body pivot 4 8 -1 rotate 0 0 -25
  cube leg size 12 2 2 from 4 7 -2
bone right_leg_3 parent body pivot 4 8 3 rotate 0 0 -25
  cube leg size 12 2 2 from 4 7 2
bone right_leg_4 parent body pivot 4 8 7 rotate 0 0 -25
  cube leg size 12 2 2 from 4 7 6
paint right_leg_1 #2a201c
paint right_leg_2 #2a201c
paint right_leg_3 #2a201c
paint right_leg_4 #2a201c
mirror right_leg_1 -> left_leg_1
mirror right_leg_2 -> left_leg_2
mirror right_leg_3 -> left_leg_3
mirror right_leg_4 -> left_leg_4

anim walk length 0.8 loop
  swing right_leg_1 rot y 6
  swing right_leg_2 rot y 6 phase 0.5
  swing right_leg_3 rot y 6
  swing right_leg_4 rot y 6 phase 0.5
  swing left_leg_1 rot y 6 phase 0.5
  swing left_leg_2 rot y 6
  swing left_leg_3 rot y 6 phase 0.5
  swing left_leg_4 rot y 6
  swing body pos y 0.4 phase 0.25

anim idle length 2.5 loop
  swing head rot y 8
  swing body scale y 0.02 offset 1
