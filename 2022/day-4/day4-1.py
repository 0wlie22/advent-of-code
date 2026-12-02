with open('day4.txt') as f:
    s = 0
    for i in f.readlines():
        elves = i.split(",")
        elf_a = elves[0].split("-")
        elf_b = elves[1].rstrip().split("-")

        rooms_a = []
        for a in range(int(elf_a[0]), int(elf_a[1]) + 1):
            rooms_a.append(a)

        rooms_b = []
        for b in range(int(elf_b[0]), int(elf_b[1]) + 1):
            rooms_b.append(b)

        res = list(dict.fromkeys(sorted(rooms_b + rooms_a)))
        if res == rooms_b or res == rooms_a:
            s += 1
    print(s)
