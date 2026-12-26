#ifndef UNIQUEOSS_CTP_H
#define UNIQUEOSS_CTP_H
#ifdef __cplusplus
extern "C" {
#endif
typedef struct CtpSession CtpSession;
/* Pass "" for defaults. Null means failure. Use one session per thread. */
CtpSession *ctp_new(const char *policy_toml);
/* UTF8 JSON request. Modes pack, shield, pack+shield and unshield take text.
   unpack takes envelope. Success returns an owned JSON string or object. */
char *ctp_call(CtpSession *ctx,const char *request);
void ctp_free(char *result);
void ctp_drop(CtpSession *ctx);
#ifdef __cplusplus
}
#endif
#endif
