package com.eduinsight.dto;

import com.eduinsight.entity.LearningReport;
import lombok.AllArgsConstructor;
import lombok.Data;

@Data
@AllArgsConstructor
public class ReportGenerateResponse {
    private LearningReport report;
    private StudentAnalysisResponse analysis;
}
