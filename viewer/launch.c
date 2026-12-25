#include <unistd.h>
#include <stdlib.h>
int main(void) {
 const char *base="/Users/swiss/tiandy-poc/viewer";
 if(chdir(base))return 2;
 setenv("PYTHONDONTWRITEBYTECODE","1",1);
 execl("/Users/swiss/tiandy-poc/viewer/env/bin/python","/Users/swiss/tiandy-poc/viewer/env/bin/python","-E","-s","viewer.py",(char*)NULL);
 return 1;
}
