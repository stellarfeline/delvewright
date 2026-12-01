scoreboard players set #placeok dw.sys 0
execute if loaded -12 64 -12 run scoreboard players add #placeok dw.sys 1
execute if loaded -12 64 0 run scoreboard players add #placeok dw.sys 1
execute if loaded -12 64 16 run scoreboard players add #placeok dw.sys 1
execute if loaded -12 64 32 run scoreboard players add #placeok dw.sys 1
execute if loaded 0 64 -12 run scoreboard players add #placeok dw.sys 1
execute if loaded 0 64 32 run scoreboard players add #placeok dw.sys 1
execute if loaded 16 64 -12 run scoreboard players add #placeok dw.sys 1
execute if loaded 16 64 32 run scoreboard players add #placeok dw.sys 1
execute if loaded 32 64 -12 run scoreboard players add #placeok dw.sys 1
execute if loaded 32 64 0 run scoreboard players add #placeok dw.sys 1
execute if loaded 32 64 16 run scoreboard players add #placeok dw.sys 1
execute if loaded 32 64 32 run scoreboard players add #placeok dw.sys 1
execute if block 0 64 0 minecraft:stone run scoreboard players add #placeok dw.sys 1
execute if block 256 64 0 minecraft:stone run scoreboard players add #placeok dw.sys 1
execute if block 256 64 7 minecraft:stone run scoreboard players add #placeok dw.sys 1
execute if block 256 64 14 minecraft:stone run scoreboard players add #placeok dw.sys 1
execute if block 513 64 0 minecraft:polished_deepslate run scoreboard players add #placeok dw.sys 1
execute if block 515 64 48 minecraft:polished_deepslate run scoreboard players add #placeok dw.sys 1
execute if block 515 64 96 minecraft:polished_deepslate run scoreboard players add #placeok dw.sys 1
execute if block 512 64 144 minecraft:deepslate_bricks run scoreboard players add #placeok dw.sys 1
execute if block 512 64 192 minecraft:deepslate_bricks run scoreboard players add #placeok dw.sys 1
execute if score #placeok dw.sys matches 21 run function gallery:world_build
