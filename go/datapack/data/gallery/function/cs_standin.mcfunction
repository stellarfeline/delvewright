summon minecraft:mannequin ~ ~ ~ {Tags:["dw_fixture","dw_standin","dw_standin_new","dw_standin_this"],pose:"standing",immovable:1b,NoGravity:1b,Invulnerable:1b,Silent:1b,hide_description:1b}
tp @e[type=minecraft:mannequin,tag=dw_standin_this,limit=1] ~ ~ ~ ~ 0
loot replace entity @e[type=minecraft:mannequin,tag=dw_standin_this,limit=1] armor.head loot gallery:standin_profile
data modify entity @e[type=minecraft:mannequin,tag=dw_standin_this,limit=1] profile set from entity @e[type=minecraft:mannequin,tag=dw_standin_this,limit=1] equipment.head.components."minecraft:profile"
item replace entity @e[type=minecraft:mannequin,tag=dw_standin_this,limit=1] armor.head from entity @s armor.head
item replace entity @e[type=minecraft:mannequin,tag=dw_standin_this,limit=1] armor.chest from entity @s armor.chest
item replace entity @e[type=minecraft:mannequin,tag=dw_standin_this,limit=1] armor.legs from entity @s armor.legs
item replace entity @e[type=minecraft:mannequin,tag=dw_standin_this,limit=1] armor.feet from entity @s armor.feet
item replace entity @e[type=minecraft:mannequin,tag=dw_standin_this,limit=1] weapon.mainhand from entity @s weapon.mainhand
item replace entity @e[type=minecraft:mannequin,tag=dw_standin_this,limit=1] weapon.offhand from entity @s weapon.offhand
tag @e[type=minecraft:mannequin,tag=dw_standin_this] remove dw_standin_this
