#ifndef PP_CORE_H
#define PP_CORE_H

#include <stdbool.h>
#include <stdint.h>

uint64_t pp_next(void);
char *pp_translate(uint64_t id, const char *dir, const char *text, const char *lang, bool context);
void pp_free(char *result);
#endif
