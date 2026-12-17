/* Optional AVX2 CPU path for the small, single-tile min-plus products in
 * ParticleGAN unified_v20. The reference computes every d[i,k]+d[k,j] in
 * an n^3 tensor and reduces along k. Keep the same fp32 operations in
 * registers. No approximate arithmetic, no change in the number of passes.
 * Compile only with -O3 -mavx2 -ffp-contract=off and default IEEE rules.
 */
#include <immintrin.h>
#include <stddef.h>
#include <string.h>

static void step(int n, const float *in, const float *rhs, float *out) {
    for (int i=0;i<n;i++) {
        for (int j=0;j<n;j+=32) {
            const float *row=in+i*n+j;
            __m256 a=_mm256_loadu_ps(row);
            __m256 b=_mm256_loadu_ps(row+8);
            __m256 c=_mm256_loadu_ps(row+16);
            __m256 d=_mm256_loadu_ps(row+24);
            for (int k=0;k<n;k++) {
                __m256 p=_mm256_set1_ps(in[i*n+k]);
                const float *right=rhs+k*n+j;
                a=_mm256_min_ps(a,_mm256_add_ps(p,_mm256_loadu_ps(right)));
                b=_mm256_min_ps(b,_mm256_add_ps(p,_mm256_loadu_ps(right+8)));
                c=_mm256_min_ps(c,_mm256_add_ps(p,_mm256_loadu_ps(right+16)));
                d=_mm256_min_ps(d,_mm256_add_ps(p,_mm256_loadu_ps(right+24)));
            }
            float *dst=out+i*n+j;
            _mm256_storeu_ps(dst,a);
            _mm256_storeu_ps(dst+8,b);
            _mm256_storeu_ps(dst+16,c);
            _mm256_storeu_ps(dst+24,d);
        }
    }
}

void minplus(int n,int passes,float *d,float *temp,float *transpose) {
    float *in=d;
    float *out=temp;
    for (int p=0;p<passes;p++) {
        step(n,in,in,out);
        float *swap=in;in=out;out=swap;
    }
    if(n>128) {
        step(n,in,in,out);
        for(int i=0;i<n;i++) for(int j=0;j<n;j++) transpose[i*n+j]=out[j*n+i];
        step(n,transpose,out,in);
    }
    if(in!=d) memcpy(d,in,sizeof(float)*n*n);
}
