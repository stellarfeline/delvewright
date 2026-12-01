scoreboard players set #trig_reach_the_vantage dw.sys 1
execute unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run title @a title {"text":" "}
execute unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run title @a subtitle {"fallback":"From here the whole hall is one picture.","translate":"delve.gallery.fx.trig.reach-the-vantage.0.narrate"}
fillbiome 22 64 19 28 70 25 gallery:atmosphere/still-air
