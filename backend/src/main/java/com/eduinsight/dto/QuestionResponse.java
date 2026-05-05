package com.eduinsight.dto;

import lombok.Data;

import java.math.BigDecimal;
import java.util.ArrayList;
import java.util.List;

@Data
public class QuestionResponse {
    private Long id;
    private Long examId;
    private String questionNo;
    private String questionText;
    private BigDecimal fullScore;
    private String questionType;
    private String mainKnowledgePoint;
    private List<String> secondaryKnowledgePoints = new ArrayList<>();
    private List<String> abilityDimensions = new ArrayList<>();
    private String difficulty;
    private BigDecimal aiConfidence;
    private String aiReason;
    private Boolean teacherConfirmed;
}
