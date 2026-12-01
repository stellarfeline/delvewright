scoreboard players add @s dw.deaths 0
scoreboard players add @s dw.death_seen 0
scoreboard players add @s dw.death_ack 0
execute if data entity @s {Health:0.0f} if score @s dw.deaths > @s dw.death_seen run function gallery:on_death_fire
execute if data entity @s {Health:0.0f} run scoreboard players operation @s dw.death_seen = @s dw.deaths
execute unless data entity @s {Health:0.0f} if score @s dw.deaths > @s dw.death_ack run function gallery:rw_begin
execute unless data entity @s {Health:0.0f} run scoreboard players operation @s dw.death_ack = @s dw.deaths
