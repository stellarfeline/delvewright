scoreboard players set #trig_hit_the_mark dw.sys 1
tellraw @a {"color":"dark_gray","text":"[dw:complete gallery trigger/hit-the-mark]"}
title @s actionbar {"fallback":"A clean hit. The mark rings against the wall.","translate":"delve.gallery.fx.trig.hit-the-mark.0.narrate"}
scoreboard players set #party dw.f_mark_struck 1
