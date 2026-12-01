scoreboard players set #m dw.rh 0
$execute store result score #m dw.rh run data get storage dw:rehearsal shots[$(s)].marked
execute if score #m dw.rh matches 1 run function gallery:creator/rehearsal/mark_next with storage dw:rehearsal arg
execute if score #m dw.rh matches 0 run function gallery:creator/rehearsal/mark_first with storage dw:rehearsal arg
