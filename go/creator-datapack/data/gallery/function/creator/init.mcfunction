scoreboard objectives add dw.note trigger
scoreboard objectives add dw.cam trigger
scoreboard objectives add dw.free trigger
scoreboard objectives add dw.cm dummy
scoreboard objectives add dw.fid dummy
scoreboard objectives add dw.fmode dummy
scoreboard objectives add dw.fload dummy
scoreboard objectives add dw.mark trigger
scoreboard objectives add dw.aim trigger
scoreboard objectives add dw.faster trigger
scoreboard objectives add dw.slower trigger
scoreboard objectives add dw.done trigger
scoreboard objectives add dw.rh dummy
scoreboard players set #k1 dw.rh 1
scoreboard players set #k2 dw.rh 2
scoreboard players set #k20 dw.rh 20
scoreboard players set #k30 dw.rh 30
scoreboard players set #k100 dw.rh 100
scoreboard players set #k1000 dw.rh 1000
scoreboard players set #kneg dw.rh -1
execute unless data storage dw:rehearsal shots run function gallery:creator/rehearsal/defaults
