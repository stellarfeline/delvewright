scoreboard players enable @a dw.note
execute as @a[scores={dw.note=1..}] at @s run function gallery:creator/stamp
scoreboard players enable @a dw.cam
scoreboard players enable @a dw.free
execute as @a[scores={dw.cam=1..}] at @s run function gallery:creator/camera/cam
execute as @a[scores={dw.free=1..}] at @s run function gallery:creator/camera/free
scoreboard players enable @a dw.mark
scoreboard players enable @a dw.aim
scoreboard players enable @a dw.faster
scoreboard players enable @a dw.slower
scoreboard players enable @a dw.done
execute as @a[scores={dw.mark=1..}] at @s run function gallery:creator/rehearsal/mark
execute as @a[scores={dw.mark=..-1}] run function gallery:creator/rehearsal/reset
execute as @a[scores={dw.aim=1..}] at @s run function gallery:creator/rehearsal/aim
execute as @a[scores={dw.faster=1..}] run function gallery:creator/rehearsal/faster
execute as @a[scores={dw.slower=1..}] run function gallery:creator/rehearsal/slower
execute as @a[scores={dw.done=1..}] run function gallery:creator/rehearsal/done
execute as @a[tag=!dw_rh_roster] run function gallery:creator/rehearsal/roster
