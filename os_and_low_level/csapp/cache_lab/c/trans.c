#include "cachelab.h"
#include <stdio.h>

int is_transpose(int M, int N, int A[N][M], int B[M][N]);

char transpose_submit_desc[] = "Transpose submission";

static void trans_32(int M, int N, int A[N][M], int B[M][N]) {
  int bi, bj, i, j, tmp = 0, d = 0;

  for (bi = 0; bi < N; bi += 8) {
    for (bj = 0; bj < M; bj += 8) {
      for (i = bi; i < bi + 8; i++) {
        for (j = bj; j < bj + 8; j++) {
          if (i != j) {
            B[j][i] = A[i][j];
          } else {
            tmp = A[i][j];
            d = i;
          }
        }
        if (bi == bj)
          B[d][d] = tmp;
      }
    }
  }
}

static void trans_64(int M, int N, int A[N][M], int B[M][N]) {
  int i, j, k;
  int a0, a1, a2, a3, a4, a5, a6, a7;

  for (i = 0; i < N; i += 8) {
    for (j = 0; j < M; j += 8) {
      for (k = 0; k < 4; k++) {
        a0 = A[i + k][j];
        a1 = A[i + k][j + 1];
        a2 = A[i + k][j + 2];
        a3 = A[i + k][j + 3];
        a4 = A[i + k][j + 4];
        a5 = A[i + k][j + 5];
        a6 = A[i + k][j + 6];
        a7 = A[i + k][j + 7];

        B[j][i + k] = a0;
        B[j + 1][i + k] = a1;
        B[j + 2][i + k] = a2;
        B[j + 3][i + k] = a3;
        B[j][i + k + 4] = a4;
        B[j + 1][i + k + 4] = a5;
        B[j + 2][i + k + 4] = a6;
        B[j + 3][i + k + 4] = a7;
      }
      for (k = 0; k < 4; k++) {
        a0 = A[i + 4][j + k];
        a1 = A[i + 5][j + k];
        a2 = A[i + 6][j + k];
        a3 = A[i + 7][j + k];
        a4 = B[j + k][i + 4];
        a5 = B[j + k][i + 5];
        a6 = B[j + k][i + 6];
        a7 = B[j + k][i + 7];

        B[j + k][i + 4] = a0;
        B[j + k][i + 5] = a1;
        B[j + k][i + 6] = a2;
        B[j + k][i + 7] = a3;
        B[j + 4 + k][i] = a4;
        B[j + 4 + k][i + 1] = a5;
        B[j + 4 + k][i + 2] = a6;
        B[j + 4 + k][i + 3] = a7;
      }
      for (k = 4; k < 8; k++) {
        a0 = A[i + k][j + 4];
        a1 = A[i + k][j + 5];
        a2 = A[i + k][j + 6];
        a3 = A[i + k][j + 7];

        B[j + 4][i + k] = a0;
        B[j + 5][i + k] = a1;
        B[j + 6][i + k] = a2;
        B[j + 7][i + k] = a3;
      }
    }
  }
}

static void trans_61x67(int M, int N, int A[N][M], int B[M][N]) {
  int bi, bj, i, j;

  for (bi = 0; bi < N; bi += 17) {
    for (bj = 0; bj < M; bj += 17) {
      for (i = bi; i < bi + 17 && i < N; i++) {
        for (j = bj; j < bj + 17 && j < M; j++)
          B[j][i] = A[i][j];
      }
    }
  }
}

char transpose_submit_desc_[] = "unused";

void transpose_submit(int M, int N, int A[N][M], int B[M][N]) {
  if (M == 32 && N == 32)
    trans_32(M, N, A, B);
  else if (M == 64 && N == 64)
    trans_64(M, N, A, B);
  else
    trans_61x67(M, N, A, B);
}

void registerFunctions(void) {
  registerTransFunction(transpose_submit, transpose_submit_desc);
}

int is_transpose(int M, int N, int A[N][M], int B[M][N]) {
  for (int i = 0; i < N; i++)
    for (int j = 0; j < M; j++)
      if (A[i][j] != B[j][i])
        return 0;
  return 1;
}
