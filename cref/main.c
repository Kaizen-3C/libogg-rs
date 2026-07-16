/* stdin->stdout op-script driver over the staged libogg 1.3.6 units.

   Each input line is a whitespace-separated script. The first token routes it:
     'A' / 'B'  -> bitwise engine (oggpack_* LSb / oggpackB_* MSb), ops:
        w V N | a | t N | c HEX N | k | y | R | r N | l N | 1 | L | v N | V | z
        (see the per-op semantics in the comments below; numeric output prints as
         32-bit signed int; buffer dumps print as "H <hex>" / "H -")
     'S' SERIAL CHUNK -> framing engine round-trip, ops:
        p|b|e LEN SEED GP  (packetin; body synthesized by LCG from SEED)
        g | f              (pageout / flush loops; pages appended to an accumulator
                            and printed as "P <hlen> <blen> <pageno> <gp> <bos> <eos>
                            <cont> <npkts> <crc>")
        x N | T N | s N    (corrupt / truncate / drop-front of the accumulator)
        D                  (decode the accumulator through ogg_sync/ogg_stream,
                            printing "N <ret>" skips, "G ..." pages, "I <ret>" pagein
                            errors, and "K <bytes> <fnv> <gp> <bos> <eos> <pno>"
                            packets, or "K -1" holes)
   Every line ends with a "." separator line. */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "bitwise.h"
#include "framing.h"

static char *nexttok(void){
  char *t=strtok(NULL," \t\r\n");
  return t?t:"0";
}

/* ---------------- bitwise engine ---------------- */

static int hexval(int c){
  if(c>='0'&&c<='9')return c-'0';
  if(c>='a'&&c<='f')return c-'a'+10;
  if(c>='A'&&c<='F')return c-'A'+10;
  return -1;
}

static void dump_buffer(oggpack_buffer *o,int msb){
  unsigned char *buf=msb?oggpackB_get_buffer(o):oggpack_get_buffer(o);
  long n=msb?oggpackB_bytes(o):oggpack_bytes(o);
  long i;
  if(!buf){printf("H -\n");return;}
  printf("H ");
  for(i=0;i<n;i++)printf("%02x",buf[i]);
  printf("\n");
}

static void run_bitwise(int msb){
  static unsigned char src[8192];
  oggpack_buffer o,r;
  int reading=0,dumped=0;
  char *tok;
  if(msb)oggpackB_writeinit(&o);else oggpack_writeinit(&o);
  while((tok=strtok(NULL," \t\r\n"))){
    switch(tok[0]){
    case 'w':{
      unsigned long v=strtoul(nexttok(),NULL,10);
      int n=atoi(nexttok());
      if(msb)oggpackB_write(&o,v,n);else oggpack_write(&o,v,n);
    }break;
    case 'a':
      if(msb)oggpackB_writealign(&o);else oggpack_writealign(&o);
      break;
    case 't':{
      long n=atol(nexttok());
      long cur=msb?oggpackB_bits(&o):oggpack_bits(&o);
      if(n<0)n=0;
      if(n>cur)n=cur;
      if(msb)oggpackB_writetrunc(&o,n);else oggpack_writetrunc(&o,n);
    }break;
    case 'c':{
      char *hex=nexttok();
      long n=atol(nexttok());
      long len=0;
      while(hex[2*len]&&hex[2*len+1]&&len<(long)sizeof(src)){
        int hi=hexval(hex[2*len]),lo=hexval(hex[2*len+1]);
        if(hi<0||lo<0)break;
        src[len]=(unsigned char)((hi<<4)|lo);
        len++;
      }
      if(n<0)n=0;
      if(n>8*len)n=8*len;
      if(msb)oggpackB_writecopy(&o,src,n);else oggpack_writecopy(&o,src,n);
    }break;
    case 'k':
      printf("k %d\n",msb?oggpackB_writecheck(&o):oggpack_writecheck(&o));
      break;
    case 'y':
      printf("y %d %d\n",
             (int)(msb?oggpackB_bytes(&o):oggpack_bytes(&o)),
             (int)(msb?oggpackB_bits(&o):oggpack_bits(&o)));
      break;
    case 'R':{
      unsigned char *buf;
      long n;
      dump_buffer(&o,msb);
      dumped=1;
      buf=msb?oggpackB_get_buffer(&o):oggpack_get_buffer(&o);
      n=msb?oggpackB_bytes(&o):oggpack_bytes(&o);
      if(buf){
        if(msb)oggpackB_readinit(&r,buf,(int)n);else oggpack_readinit(&r,buf,(int)n);
        reading=1;
      }
    }break;
    case 'r':{
      int n=atoi(nexttok());
      if(reading)printf("%d\n",(int)(msb?oggpackB_read(&r,n):oggpack_read(&r,n)));
    }break;
    case 'l':{
      int n=atoi(nexttok());
      if(reading)printf("%d\n",(int)(msb?oggpackB_look(&r,n):oggpack_look(&r,n)));
    }break;
    case '1':
      if(reading)printf("%d\n",(int)(msb?oggpackB_read1(&r):oggpack_read1(&r)));
      break;
    case 'L':
      if(reading)printf("%d\n",(int)(msb?oggpackB_look1(&r):oggpack_look1(&r)));
      break;
    case 'v':{
      int n=atoi(nexttok());
      if(reading){if(msb)oggpackB_adv(&r,n);else oggpack_adv(&r,n);}
    }break;
    case 'V':
      if(reading){if(msb)oggpackB_adv1(&r);else oggpack_adv1(&r);}
      break;
    case 'z':
      if(reading)
        printf("z %d %d\n",
               (int)(msb?oggpackB_bytes(&r):oggpack_bytes(&r)),
               (int)(msb?oggpackB_bits(&r):oggpack_bits(&r)));
      break;
    case 'E':   /* reset the write buffer (oggpack_reset/oggpackB_reset) */
      if(msb)oggpackB_reset(&o);else oggpack_reset(&o);
      break;
    default:
      break;
    }
  }
  if(!dumped){
    dump_buffer(&o,msb);
    printf("y %d %d\n",
           (int)(msb?oggpackB_bytes(&o):oggpack_bytes(&o)),
           (int)(msb?oggpackB_bits(&o):oggpack_bits(&o)));
  }
  if(msb)oggpackB_writeclear(&o);else oggpack_writeclear(&o);
}

/* ---------------- framing engine ---------------- */

#define ACCUM_MAX (4*1024*1024)
#define PKT_MAX   (256*1024)

static unsigned char accum[ACCUM_MAX];
static long accum_len;
static unsigned char pktbuf[PKT_MAX];

static void synth(unsigned char *dst,long len,unsigned long seed){
  long i;
  for(i=0;i<len;i++){
    seed=(seed*1103515245UL+12345UL)&0xffffffffUL;
    dst[i]=(unsigned char)((seed>>16)&0xff);
  }
}

static unsigned long fnv32(const unsigned char *p,long n){
  unsigned long h=2166136261UL;
  long i;
  for(i=0;i<n;i++){
    h^=p[i];
    h=(h*16777619UL)&0xffffffffUL;
  }
  return h;
}

static void emit_page(const ogg_page *og){
  unsigned long crc=0;
  if(og->header_len>=26)
    crc=(unsigned long)og->header[22]|((unsigned long)og->header[23]<<8)|
        ((unsigned long)og->header[24]<<16)|((unsigned long)og->header[25]<<24);
  if(accum_len+og->header_len+og->body_len<=ACCUM_MAX){
    memcpy(accum+accum_len,og->header,og->header_len);
    accum_len+=og->header_len;
    memcpy(accum+accum_len,og->body,og->body_len);
    accum_len+=og->body_len;
  }
  printf("P %ld %ld %ld %lld %d %d %d %d %08lx\n",
         og->header_len,og->body_len,ogg_page_pageno(og),
         (long long)ogg_page_granulepos(og),ogg_page_bos(og)?1:0,
         ogg_page_eos(og)?1:0,ogg_page_continued(og)?1:0,
         ogg_page_packets(og),crc);
}

static void run_framing(void){
  ogg_stream_state os,ds;
  ogg_sync_state oy;
  ogg_page og;
  ogg_packet op,dp;
  long serial=atol(nexttok());
  long chunk=atol(nexttok());
  long pno=0;
  char *tok;
  ogg_stream_init(&os,(int)serial);
  accum_len=0;
  while((tok=strtok(NULL," \t\r\n"))){
    switch(tok[0]){
    case 'p': case 'b': case 'e':{
      int kind=tok[0];
      long len=atol(nexttok());
      unsigned long seed=strtoul(nexttok(),NULL,10);
      long long gp=atoll(nexttok());
      if(len<0)len=0;
      if(len>PKT_MAX)len=PKT_MAX;
      synth(pktbuf,len,seed);
      op.packet=pktbuf;
      op.bytes=len;
      op.b_o_s=(kind=='b');
      op.e_o_s=(kind=='e');
      op.granulepos=(ogg_int64_t)gp;
      op.packetno=pno++;
      ogg_stream_packetin(&os,&op);
    }break;
    case 'g':
      while(ogg_stream_pageout(&os,&og)>0)
        emit_page(&og);
      break;
    case 'f':
      while(ogg_stream_flush(&os,&og)>0)
        emit_page(&og);
      break;
    case 'x':{
      long n=atol(nexttok());
      if(accum_len>0)accum[((n%accum_len)+accum_len)%accum_len]^=0xff;
    }break;
    case 'T':{
      long n=atol(nexttok());
      if(n<0)n=0;
      if(n<accum_len)accum_len=n;
    }break;
    case 's':{
      long n=atol(nexttok());
      if(n<0)n=0;
      if(n>accum_len)n=accum_len;
      memmove(accum,accum+n,accum_len-n);
      accum_len-=n;
    }break;
    case 'i':{   /* iovecin: synthesized body split into 2 iovecs */
      long len=atol(nexttok());
      unsigned long seed=strtoul(nexttok(),NULL,10);
      long long gp=atoll(nexttok());
      ogg_iovec_t iov[2];
      long half;
      if(len<0)len=0;
      if(len>PKT_MAX)len=PKT_MAX;
      synth(pktbuf,len,seed);
      half=len/2;
      iov[0].iov_base=pktbuf;       iov[0].iov_len=(size_t)half;
      iov[1].iov_base=pktbuf+half;  iov[1].iov_len=(size_t)(len-half);
      ogg_stream_iovecin(&os,iov,2,0,(ogg_int64_t)gp);
      pno++;
    }break;
    case 'O':{   /* pageout_fill */
      int nfill=atoi(nexttok());
      while(ogg_stream_pageout_fill(&os,&og,nfill)>0)
        emit_page(&og);
    }break;
    case 'F':{   /* flush_fill */
      int nfill=atoi(nexttok());
      while(ogg_stream_flush_fill(&os,&og,nfill)>0)
        emit_page(&og);
    }break;
    case 'Q':    /* eos + check queries */
      printf("Q %d %d\n",ogg_stream_eos(&os),ogg_stream_check(&os));
      break;
    case 'Y':    /* reset encode stream */
      ogg_stream_reset(&os);
      break;
    case 'W':{   /* reset_serialno */
      long ser=atol(nexttok());
      ogg_stream_reset_serialno(&os,(int)ser);
    }break;
    case 'd':{   /* alt decode: sync_pageout + page_version + packetpeek + sync_reset */
      long fed=0;
      long step=(chunk<=0)?accum_len:chunk;
      ogg_sync_init(&oy);
      ogg_stream_init(&ds,(int)serial);
      if(step<=0)step=1;
      while(fed<accum_len||fed==0){
        long now=accum_len-fed;
        char *buf;
        if(now>step)now=step;
        if(now>0){
          buf=ogg_sync_buffer(&oy,now);
          if(!buf)break;
          memcpy(buf,accum+fed,now);
          ogg_sync_wrote(&oy,now);
          fed+=now;
        }
        while(ogg_sync_pageout(&oy,&og)>0){
          printf("H %d %d %ld %d\n",
                 ogg_page_version(&og),ogg_page_serialno(&og),
                 ogg_page_pageno(&og),ogg_page_packets(&og));
          ogg_stream_pagein(&ds,&og);
          for(;;){
            ogg_packet pp;
            int pk=ogg_stream_packetpeek(&ds,&pp);
            int po=ogg_stream_packetout(&ds,&dp);
            if(po==0)break;
            if(po<0){printf("K -1\n");continue;}
            printf("k %ld %08lx %lld %ld %ld %lld pk=%d\n",
                   dp.bytes,fnv32(dp.packet,dp.bytes),
                   (long long)dp.granulepos,dp.b_o_s,dp.e_o_s,
                   (long long)dp.packetno,
                   (pk>0 && pp.bytes==dp.bytes)?1:0);
          }
        }
        if(accum_len==0)break;
      }
      ogg_sync_reset(&oy);
      printf("qr %d\n",ogg_sync_check(&oy));
      ogg_stream_clear(&ds);
      ogg_sync_clear(&oy);
    }break;
    case 'D':{
      long fed=0;
      long step=(chunk<=0)?accum_len:chunk;
      ogg_sync_init(&oy);
      ogg_stream_init(&ds,(int)serial);
      if(step<=0)step=1;
      while(fed<accum_len||fed==0){
        long now=accum_len-fed;
        char *buf;
        if(now>step)now=step;
        if(now>0){
          buf=ogg_sync_buffer(&oy,now);
          if(!buf)break;
          memcpy(buf,accum+fed,now);
          ogg_sync_wrote(&oy,now);
          fed+=now;
        }
        for(;;){
          long ret=ogg_sync_pageseek(&oy,&og);
          if(ret==0)break;
          if(ret<0){
            printf("N %ld\n",ret);
            continue;
          }
          printf("G %ld %d %ld %lld %d %d %d %d\n",
                 ret,ogg_page_serialno(&og),ogg_page_pageno(&og),
                 (long long)ogg_page_granulepos(&og),ogg_page_bos(&og)?1:0,
                 ogg_page_eos(&og)?1:0,ogg_page_continued(&og)?1:0,
                 ogg_page_packets(&og));
          {
            int iret=ogg_stream_pagein(&ds,&og);
            if(iret)printf("I %d\n",iret);
          }
          for(;;){
            int pret=ogg_stream_packetout(&ds,&dp);
            if(pret==0)break;
            if(pret<0){
              printf("K -1\n");
              continue;
            }
            printf("K %ld %08lx %lld %ld %ld %lld\n",
                   dp.bytes,fnv32(dp.packet,dp.bytes),
                   (long long)dp.granulepos,dp.b_o_s,dp.e_o_s,
                   (long long)dp.packetno);
          }
        }
        if(accum_len==0)break;
      }
      ogg_stream_clear(&ds);
      ogg_sync_clear(&oy);
    }break;
    default:
      break;
    }
  }
  ogg_stream_clear(&os);
}

/* ---------------- dispatcher ---------------- */

int main(void){
  static char line[65536];
  while(fgets(line,sizeof line,stdin)){
    char *tok=strtok(line," \t\r\n");
    if(!tok)continue;
    if(tok[0]=='A')run_bitwise(0);
    else if(tok[0]=='B')run_bitwise(1);
    else if(tok[0]=='S')run_framing();
    printf(".\n");
  }
  return 0;
}
