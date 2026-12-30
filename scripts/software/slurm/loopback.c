#define _GNU_SOURCE
#include <dlfcn.h>
#include <netdb.h>
#include <string.h>

/* glibc's AI_ADDRCONFIG excludes loopback-only interfaces. The scheduler
 * resolves just these local endpoints inside the network-disabled test node. */
int getaddrinfo(const char *node, const char *service, const struct addrinfo *hints,
                struct addrinfo **result)
{
    int (*resolve)(const char *, const char *, const struct addrinfo *, struct addrinfo **);
    resolve = dlsym(RTLD_NEXT, "getaddrinfo");
    if (resolve == NULL)
        return EAI_FAIL;
    if (hints != NULL && (node == NULL || strcmp(node, "127.0.0.1") == 0 ||
                          strcmp(node, "localhost") == 0 || strcmp(node, "hydroflow-node") == 0)) {
        struct addrinfo local = *hints;
        local.ai_flags &= ~AI_ADDRCONFIG;
        return resolve(node, service, &local, result);
    }
    return resolve(node, service, hints, result);
}
