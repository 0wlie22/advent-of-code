#include <stdio.h>
#include <stdlib.h>
#include <string.h>

int *convert_string_to_array(char *line, size_t *size) {
  size_t capacity = 10;
  int *array = malloc(capacity * sizeof(int));
  if (!array) {
    fprintf(stderr, "Memory allocation failed\n");
    exit(EXIT_FAILURE);
  }

  *size = 0;
  char *token = strtok(line, " ");
  while (token != NULL) {
    if (*size >= capacity) {
      capacity *= 2;
      array = realloc(array, capacity * sizeof(int));
      if (!array) {
        fprintf(stderr, "Memory reallocation failed\n");
        exit(EXIT_FAILURE);
      }
    }
    array[(*size)++] = atoi(token);
    token = strtok(NULL, " ");
  }

  return array;
}

int *remove_element(int *list_array, size_t *size, int index) {
  int *new_array = malloc((*size - 1) * sizeof(int));
  if (!new_array) {
    fprintf(stderr, "Memory allocation failed\n");
    exit(EXIT_FAILURE);
  }

  for (size_t i = 0; i < *size; i++) {
    if (i < index) {
      new_array[i] = list_array[i];
    } else if (i > index) {
      new_array[i - 1] = list_array[i];
    }
  }

  *size = *size - 1;
  return new_array;
}

int check_if_safe(int *list_array, size_t size, int already_checked) {
  int previous_element = list_array[0];
  int state = (list_array[1] - previous_element) < 0 ? 1 : 0;
  for (size_t i = 1; i < size; i++) {
    if (list_array[i] == previous_element ||
        abs(list_array[i] - previous_element) > 3 ||
        ((list_array[i] - previous_element) < 0) != state) {
      if (already_checked) {
        return 0;
      } else {
        int *new_array = remove_element(list_array, &size, i);
        int result = check_if_safe(new_array, size, 1);
        free(new_array);
        return result;
      }
    }

    previous_element = list_array[i];
  }
  return 1;
}

int main(int argc, char *argv[]) {
  if (argc < 2) {
    fprintf(stderr, "Usage: %s <filename>\n", argv[0]);
    return 1;
  }

  char *filename = argv[1];
  FILE *fptr = fopen(filename, "r");
  if (fptr == NULL) {
    printf("Cannot open file \n");
    return 1;
  }

  char *line = NULL;
  size_t len = 0;
  ssize_t read;
  int count_of_safe_lines = 0;

  while ((read = getline(&line, &len, fptr)) != -1) {
    size_t size;
    int *list_array = convert_string_to_array(line, &size);
    if (check_if_safe(list_array, size, 0)) {
      count_of_safe_lines++;
    }
    free(list_array);
  }

  free(line);
  fclose(fptr);

  printf("Number of safe lines: %d\n", count_of_safe_lines);

  return 0;
}
