/* libogg 1.3.6 oggpack (LSb) / oggpackB (MSb) bit-packing interface
   (the oggpack slice of ogg/ogg.h). Implemented by bitwise.c. */
#ifndef OGG_BITWISE_H
#define OGG_BITWISE_H

#include "ogg_types.h"

typedef struct {
  long endbyte;
  int  endbit;

  unsigned char *buffer;
  unsigned char *ptr;
  long storage;
} oggpack_buffer;

void  oggpack_writeinit(oggpack_buffer *b);
int   oggpack_writecheck(oggpack_buffer *b);
void  oggpack_writetrunc(oggpack_buffer *b,long bits);
void  oggpack_writealign(oggpack_buffer *b);
void  oggpack_writecopy(oggpack_buffer *b,void *source,long bits);
void  oggpack_reset(oggpack_buffer *b);
void  oggpack_writeclear(oggpack_buffer *b);
void  oggpack_readinit(oggpack_buffer *b,unsigned char *buf,int bytes);
void  oggpack_write(oggpack_buffer *b,unsigned long value,int bits);
long  oggpack_look(oggpack_buffer *b,int bits);
long  oggpack_look1(oggpack_buffer *b);
void  oggpack_adv(oggpack_buffer *b,int bits);
void  oggpack_adv1(oggpack_buffer *b);
long  oggpack_read(oggpack_buffer *b,int bits);
long  oggpack_read1(oggpack_buffer *b);
long  oggpack_bytes(oggpack_buffer *b);
long  oggpack_bits(oggpack_buffer *b);
unsigned char *oggpack_get_buffer(oggpack_buffer *b);

void  oggpackB_writeinit(oggpack_buffer *b);
int   oggpackB_writecheck(oggpack_buffer *b);
void  oggpackB_writetrunc(oggpack_buffer *b,long bits);
void  oggpackB_writealign(oggpack_buffer *b);
void  oggpackB_writecopy(oggpack_buffer *b,void *source,long bits);
void  oggpackB_reset(oggpack_buffer *b);
void  oggpackB_writeclear(oggpack_buffer *b);
void  oggpackB_readinit(oggpack_buffer *b,unsigned char *buf,int bytes);
void  oggpackB_write(oggpack_buffer *b,unsigned long value,int bits);
long  oggpackB_look(oggpack_buffer *b,int bits);
long  oggpackB_look1(oggpack_buffer *b);
void  oggpackB_adv(oggpack_buffer *b,int bits);
void  oggpackB_adv1(oggpack_buffer *b);
long  oggpackB_read(oggpack_buffer *b,int bits);
long  oggpackB_read1(oggpack_buffer *b);
long  oggpackB_bytes(oggpack_buffer *b);
long  oggpackB_bits(oggpack_buffer *b);
unsigned char *oggpackB_get_buffer(oggpack_buffer *b);

#endif
