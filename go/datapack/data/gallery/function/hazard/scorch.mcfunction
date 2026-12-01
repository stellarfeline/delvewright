# Every quarter second, whoever the east pit has caught takes fire damage.
execute as @a[tag=dw_caught_east_pit] run damage @s 4 minecraft:on_fire
schedule function gallery:hazard/scorch 5t replace
