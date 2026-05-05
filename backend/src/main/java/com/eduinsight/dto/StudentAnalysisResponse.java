package com.eduinsight.dto;

import lombok.Data;

import java.math.BigDecimal;
import java.util.ArrayList;
import java.util.List;

@Data
public class StudentAnalysisResponse {
    private Long studentId;
    private Long examId;
    private BigDecimal totalScore = BigDecimal.ZERO;
    private BigDecimal fullScore = BigDecimal.ZERO;
    private BigDecimal scoreRate = BigDecimal.ZERO;
    private boolean dataInsufficient;
    private String message;
    private List<MetricDTO> questionTypeRates = new ArrayList<>();
    private List<MetricDTO> knowledgePointRates = new ArrayList<>();
    private List<MetricDTO> weakQuestionTypes = new ArrayList<>();
    private List<MetricDTO> weakKnowledgePoints = new ArrayList<>();
    private List<MetricDTO> advantageQuestionTypes = new ArrayList<>();
}
