def check_duplicates(elements):
    if len(elements) == len(set(elements)):
        return False
    else:
        return True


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

        rooms = rooms_a + rooms_b
        res = check_duplicates(rooms)
        if res:
            s += 1
    print(s)
