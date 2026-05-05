package com.eduinsight.dto;

import lombok.Data;

import java.math.BigDecimal;
import java.util.ArrayList;
import java.util.List;

@Data
public class ClassSummaryResponse {
    private Long examId;
    private String grade;
    private String className;
    private BigDecimal averageScore = BigDecimal.ZERO;
    private BigDecimal fullScore = BigDecimal.ZERO;
    private Integer studentCount = 0;
    private List<MetricDTO> highFrequencyWeakQuestionTypes = new ArrayList<>();
    private List<MetricDTO> highFrequencyWeakKnowledgePoints = new ArrayList<>();
    private String summaryText;
}
