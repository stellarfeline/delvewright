scoreboard players add #bk_marshal_1 dw.sys 1
execute if score #bk_marshal_1 dw.sys matches 2.. run scoreboard players set #bk_marshal_1 dw.sys 1
execute if score #bk_marshal_1 dw.sys matches 1 run tellraw @s [{"color":"yellow","fallback":"The Marshal","translate":"delve.gallery.npc.marshal.name"},{"text":": "},{"fallback":"Form up.","italic":true,"translate":"delve.gallery.cast.near-hall.marshal.1.bark.0"}]
