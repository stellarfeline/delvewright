scoreboard players set #trig_the_count_reaches_three dw.sys 1
tellraw @a {"color":"dark_gray","text":"[dw:complete gallery trigger/the-count-reaches-three]"}
title @a actionbar {"fallback":"The Curator's Count reaches its third mark.","translate":"delve.gallery.fx.trig.the-count-reaches-three.0.narrate"}
scoreboard players set #party dw.f_count_reached 1
