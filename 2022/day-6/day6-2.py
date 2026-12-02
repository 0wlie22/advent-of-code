def check_duplicates(elements):
    if len(elements) == len(set(elements)):
        return False
    return True


with open('day6.txt') as f:

    line = str(f.readline())
    elem = list(line[:14])
    count = 0
    for i in range(4, len(line)):
        elem.append(line[i])
        elem.pop(0)
        dupl = check_duplicates(elem)
        if not dupl:
            print(elem, i + 1)
            break
