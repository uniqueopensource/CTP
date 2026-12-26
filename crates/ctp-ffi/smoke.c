#include "ctp.h"
#include <assert.h>
#include <string.h>
int main(void) {
  CtpSession *s = ctp_new("");
  assert(s);
  char *out = ctp_call(s,"{\"mode\":\"shield\",\"text\":\"a@b.test\"}");
  assert(out && strstr(out,"[[EMAIL_1]]") && !strstr(out,"a@b.test"));
  ctp_free(out);
  out=ctp_call(s,"{\"mode\":\"unshield\",\"text\":\"[[EMAIL_1]]\"}");
  assert(out && !strcmp(out,"\"a@b.test\""));
  ctp_free(out); ctp_drop(s); ctp_free(NULL); return 0;
}
