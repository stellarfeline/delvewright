scoreboard players add #wmus_n dw.sys 1
scoreboard players set #wmus_t dw.sys 0
scoreboard players set #wmus_k dw.sys 0
execute if data entity @s {equipment:{mainhand:{id:"minecraft:wooden_sword"}}} run scoreboard players add #wmus_k dw.sys 1
execute store result score #wmus_mh dw.sys run attribute @s minecraft:max_health base get 1000
execute store result score #wmus_ms dw.sys run attribute @s minecraft:movement_speed base get 1000
execute store result score #wmus_ar dw.sys run attribute @s minecraft:armor get 1000
execute store result score #wmus_at dw.sys run attribute @s minecraft:armor_toughness get 1000
scoreboard players set #wmus_ad dw.sys -1
execute store result score #wmus_ad dw.sys run attribute @s minecraft:attack_damage base get 1000
scoreboard players set #wmus_fr dw.sys -1
execute store result score #wmus_fr dw.sys run attribute @s minecraft:follow_range base get 1000
scoreboard players set #wmus_ade dw.sys -1
execute store result score #wmus_ade dw.sys run attribute @s minecraft:attack_damage get 1000
tellraw @a {"color":"dark_gray","extra":[{"score":{"name":"#wmus_seq","objective":"dw.sys"}},{"text":" "},{"score":{"name":"#wmus_t","objective":"dw.sys"}},{"text":" "},{"score":{"name":"#wmus_k","objective":"dw.sys"}},{"text":" "},{"score":{"name":"#wmus_mh","objective":"dw.sys"}},{"text":" "},{"score":{"name":"#wmus_ar","objective":"dw.sys"}},{"text":" "},{"score":{"name":"#wmus_at","objective":"dw.sys"}},{"text":" "},{"score":{"name":"#wmus_ms","objective":"dw.sys"}},{"text":" "},{"score":{"name":"#wmus_ad","objective":"dw.sys"}},{"text":" "},{"score":{"name":"#wmus_fr","objective":"dw.sys"}},{"text":" "},{"score":{"name":"#wmus_ade","objective":"dw.sys"}},{"text":"]"}],"text":"[dw:musterbody gallery wave/muster "}
