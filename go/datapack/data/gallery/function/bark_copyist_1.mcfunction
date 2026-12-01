scoreboard players add #bk_copyist_1 dw.sys 1
execute if score #bk_copyist_1 dw.sys matches 2.. run scoreboard players set #bk_copyist_1 dw.sys 1
execute if score #bk_copyist_1 dw.sys matches 1 run tellraw @s [{"color":"yellow","fallback":"The Copyist","translate":"delve.gallery.npc.copyist.name"},{"text":": "},{"fallback":"Mind the ink.","italic":true,"translate":"delve.gallery.cast.near-hall.copyist.0.bark.0"}]
