use super::{FunctionSizeBreakdown, SectionSizeBreakdown, SizeAnalysis, WasmAnalysis};

pub fn build_size_analysis(wasm: &WasmAnalysis) -> SizeAnalysis {
    let mut section_sizes = wasm
        .sections
        .iter()
        .map(|section| SectionSizeBreakdown {
            name: section.name.clone(),
            id: section.id,
            bytes: section.size_bytes,
            percentage: section.percentage,
            item_count: section.item_count,
        })
        .collect::<Vec<_>>();
    section_sizes.sort_by(|a, b| b.bytes.cmp(&a.bytes).then_with(|| a.name.cmp(&b.name)));

    let mut function_sizes = wasm
        .functions
        .iter()
        .map(|function| FunctionSizeBreakdown {
            index: function.index,
            name: function.name.clone(),
            bytes: function.size_bytes,
            percentage: function.percentage,
            instruction_count: function.instruction_count,
        })
        .collect::<Vec<_>>();
    function_sizes.sort_by(|a, b| b.bytes.cmp(&a.bytes).then_with(|| a.index.cmp(&b.index)));

    let section_bytes = wasm.sections.iter().map(|section| section.size_bytes).sum();
    let custom_section_bytes = wasm
        .sections
        .iter()
        .filter(|section| section.id == 0 || section.name.starts_with("custom"))
        .map(|section| section.size_bytes)
        .sum();
    SizeAnalysis {
        total_bytes: wasm.file_size,
        section_bytes,
        custom_section_bytes,
        name_section_bytes: wasm.name_section_bytes,
        data_bytes: wasm.data_bytes,
        code_bytes: wasm.code_bytes,
        sections: section_sizes.clone(),
        functions: function_sizes.clone(),
        top_sections: section_sizes.into_iter().take(12).collect(),
        top_functions: function_sizes.into_iter().take(25).collect(),
    }
}
