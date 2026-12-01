scoreboard players set #act_take_the_second_seal dw.sys 1
item replace entity @e[tag=dw_holder_second_seal_frame,limit=1] contents with minecraft:paper[custom_name={"fallback":"Hall Seal","italic":false,"translate":"delve.gallery.obj.near-hall.take-the-second-seal.item_name"},custom_data={dw_collect:"obj/take-the-second-seal"}] 1
data merge entity @e[tag=dw_holder_second_seal_frame,limit=1] {Fixed:0b,Invulnerable:0b}
