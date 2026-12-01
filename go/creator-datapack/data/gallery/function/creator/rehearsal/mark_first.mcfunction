$data modify storage dw:rehearsal shots[$(s)].path set value [{x:$(x),y:$(y),z:$(z)}]
$data modify storage dw:rehearsal shots[$(s)].pstr set value "$(x),$(y),$(z)"
$data modify storage dw:rehearsal shots[$(s)].marked set value 1
