scoreboard players set #trig_the_hall_stands_open dw.sys 1
tellraw @a {"fallback":"Somewhere past the case a bolt draws back: the hall stands open.","translate":"delve.gallery.fx.trig.the-hall-stands-open.0.narrate"}
execute if score #party dw.c_count_kept matches 1 run tellraw @a {"fallback":"The Curator's Count is already three marks deep.","translate":"delve.gallery.fx.trig.the-hall-stands-open.1.narrate"}
