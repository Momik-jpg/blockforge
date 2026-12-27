# Vorlage: Schleim (Würfel mit Kern und Augen). Mob schaut nach -z.

model slime
texture 64x64
style noise 0.1 edge 0.25 shade 0.6

bone body pivot 0 0 0
  cube shell size 14 14 14 at 0 0 0
  paint body #6ac46a

bone core parent body pivot 0 4 0
  cube core size 7 7 7 at 0 3.5 0
  paint core #3a8a3a

bone right_eye parent body pivot 3 9 -7
  cube eye size 2 2 1 from 2 8 -7.5
  paint right_eye #1a2a1a
mirror right_eye -> left_eye

anim bounce length 1 loop
  key body scale 0 1 1 1
  key body scale 0.2 1.15 0.8 1.15 ease easeOutQuad
  key body scale 0.45 0.9 1.15 0.9 ease easeOutQuad
  key body scale 1 1 1 1 ease easeInOutSine
  key body pos 0 0 0 0
  key body pos 0.2 0 0 0
  key body pos 0.55 0 6 0 ease easeOutQuad
  key body pos 0.85 0 0 0 ease easeInQuad
  key body pos 1 0 0 0

anim idle length 2 loop
  swing body scale y 0.04 offset 1
  swing core pos y 0.5
