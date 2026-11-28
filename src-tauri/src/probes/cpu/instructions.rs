//! Conjuntos de instruções pelo CPUID, na ordem em que o CPU-Z lista: base
//! x86, SIMD, AVX-512 e AMX, criptografia, bits e extensões de sistema.

use raw_cpuid::{native_cpuid::CpuIdReaderNative, CpuId};

pub fn collect(cpuid: &CpuId<CpuIdReaderNative>) -> Vec<String> {
    let f = cpuid.get_feature_info();
    let e = cpuid.get_extended_feature_info();
    let x = cpuid.get_extended_processor_and_feature_identifiers();
    let has_f = |check: fn(&raw_cpuid::FeatureInfo) -> bool| f.as_ref().is_some_and(check);
    let has_e = |check: fn(&raw_cpuid::ExtendedFeatures) -> bool| e.as_ref().is_some_and(check);
    let has_x = |check: fn(&raw_cpuid::ExtendedProcessorFeatureIdentifiers) -> bool| {
        x.as_ref().is_some_and(check)
    };

    let flags: [(&str, bool); 58] = [
        ("MMX", has_f(|f| f.has_mmx())),
        ("SSE", has_f(|f| f.has_sse())),
        ("SSE2", has_f(|f| f.has_sse2())),
        ("SSE3", has_f(|f| f.has_sse3())),
        ("SSSE3", has_f(|f| f.has_ssse3())),
        ("SSE4.1", has_f(|f| f.has_sse41())),
        ("SSE4.2", has_f(|f| f.has_sse42())),
        ("SSE4A", has_x(|x| x.has_sse4a())),
        ("x86-64", has_x(|x| x.has_64bit_mode())),
        ("NX", has_x(|x| x.has_execute_disable())),
        ("CX8", has_f(|f| f.has_cmpxchg8b())),
        ("CX16", has_f(|f| f.has_cmpxchg16b())),
        ("LAHF/SAHF", has_x(|x| x.has_lahf_sahf())),
        ("MOVBE", has_f(|f| f.has_movbe())),
        ("POPCNT", has_f(|f| f.has_popcnt())),
        ("LZCNT", has_x(|x| x.has_lzcnt())),
        ("PREFETCHW", has_x(|x| x.has_prefetchw())),
        ("RDTSCP", has_x(|x| x.has_rdtscp())),
        ("F16C", has_f(|f| f.has_f16c())),
        ("FMA3", has_f(|f| f.has_fma())),
        ("FMA4", has_x(|x| x.has_fma4())),
        ("XOP", has_x(|x| x.has_xop())),
        ("AVX", has_f(|f| f.has_avx())),
        ("AVX2", has_e(|e| e.has_avx2())),
        ("AVX-VNNI", has_e(|e| e.has_avx_vnni())),
        ("AVX-IFMA", has_e(|e| e.has_avx_ifma())),
        ("AVX-VNNI-INT8", has_e(|e| e.has_avx_vnni_int8())),
        ("AVX-NE-CONVERT", has_e(|e| e.has_avx_ne_convert())),
        ("AVX10", has_e(|e| e.has_avx10())),
        ("AVX-512F", has_e(|e| e.has_avx512f())),
        ("AVX-512DQ", has_e(|e| e.has_avx512dq())),
        ("AVX-512CD", has_e(|e| e.has_avx512cd())),
        ("AVX-512BW", has_e(|e| e.has_avx512bw())),
        ("AVX-512VL", has_e(|e| e.has_avx512vl())),
        ("AVX-512IFMA", has_e(|e| e.has_avx512_ifma())),
        ("AVX-512VBMI", has_e(|e| e.has_avx512vbmi())),
        ("AVX-512VBMI2", has_e(|e| e.has_avx512vbmi2())),
        ("AVX-512VNNI", has_e(|e| e.has_avx512vnni())),
        ("AVX-512BITALG", has_e(|e| e.has_avx512bitalg())),
        ("AVX-512VPOPCNTDQ", has_e(|e| e.has_avx512vpopcntdq())),
        ("AVX-512BF16", has_e(|e| e.has_avx512_bf16())),
        ("AVX-512FP16", has_e(|e| e.has_avx512_fp16())),
        (
            "AVX-512VP2INTERSECT",
            has_e(|e| e.has_avx512_vp2intersect()),
        ),
        ("AMX-TILE", has_e(|e| e.has_amx_tile())),
        ("AMX-INT8", has_e(|e| e.has_amx_int8())),
        ("AMX-BF16", has_e(|e| e.has_amx_bf16())),
        ("AES-NI", has_f(|f| f.has_aesni())),
        ("PCLMULQDQ", has_f(|f| f.has_pclmulqdq())),
        ("VAES", has_e(|e| e.has_vaes())),
        ("VPCLMULQDQ", has_e(|e| e.has_vpclmulqdq())),
        ("GFNI", has_e(|e| e.has_gfni())),
        ("SHA", has_e(|e| e.has_sha())),
        ("RDRAND", has_f(|f| f.has_rdrand())),
        ("RDSEED", has_e(|e| e.has_rdseed())),
        ("BMI1", has_e(|e| e.has_bmi1())),
        ("BMI2", has_e(|e| e.has_bmi2())),
        ("ADX", has_e(|e| e.has_adx())),
        ("TBM", has_x(|x| x.has_tbm())),
    ];
    let system: [(&str, bool); 8] = [
        ("XSAVE", has_f(|f| f.has_xsave())),
        ("CLFLUSHOPT", has_e(|e| e.has_clflushopt())),
        ("TSX", has_e(|e| e.has_rtm())),
        ("SGX", has_e(|e| e.has_sgx())),
        ("CET-SS", has_e(|e| e.has_cet_ss())),
        ("WAITPKG", has_e(|e| e.has_waitpkg())),
        ("VT-x", has_f(|f| f.has_vmx())),
        ("AMD-V", has_x(|x| x.has_svm())),
    ];

    flags
        .iter()
        .chain(system.iter())
        .filter(|(_, present)| *present)
        .map(|(name, _)| (*name).to_string())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpu_x86_64_tem_a_base_e_nada_repetido() {
        let sets = collect(&CpuId::new());
        for required in ["MMX", "SSE", "SSE2", "x86-64"] {
            assert!(sets.iter().any(|s| s == required), "faltou {required}");
        }
        let mut unique = sets.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(unique.len(), sets.len());
    }

    #[test]
    fn lista_maior_que_a_da_v0_2() {
        // A v0.2 parava em 16 nomes; qualquer x86-64 atual passa de 20
        // (SSE3, POPCNT, CX16, LAHF/SAHF, XSAVE, NX...).
        assert!(collect(&CpuId::new()).len() > 20);
    }
}
