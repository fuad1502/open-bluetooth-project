#include <irq.h>
#include <generated/csr.h>
#include <stdio.h>

int main(void) {
#ifdef CONFIG_CPU_HAS_INTERRUPT
  irq_setmask(0);
  irq_setie(1);
#endif

  printf("Hello, world!\n");

  while (1) {
  }

  return 0;
}
