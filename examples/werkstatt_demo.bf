# Werkstatt-Demo: Formen (rod, sphere, cylinder) und Materialien
model werkstatt_demo
texture 64x64

bone body pivot 0 10 0
  cube rumpf size 8 7 12 at 0 7 0
bone kopf parent body pivot 0 14 -6
  sphere schaedel at 0 15 -9 radius 3.5
  rod horn_r from 2 17 -9 to 4 22 -6 thick 1
  rod horn_l from -2 17 -9 to -4 22 -6 thick 1
bone schwanz parent body pivot 0 12 6
  rod s1 from 0 12 6 to 0 10 13 thick 2
  rod s2 from 0 10 13 to 0 11 18 thick 1.5
bone bein_vr parent body pivot 3 7 -4
  cylinder bein at 3 0 -4 radius 1.4 height 7
bone bein_vl parent body pivot -3 7 -4
  cylinder bein at -3 0 -4 radius 1.4 height 7
bone bein_hr parent body pivot 3 7 4
  cylinder bein at 3 0 4 radius 1.4 height 7
bone bein_hl parent body pivot -3 7 4
  cylinder bein at -3 0 4 radius 1.4 height 7
