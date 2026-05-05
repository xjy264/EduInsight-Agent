package com.eduinsight.dto;

import jakarta.validation.constraints.DecimalMin;
import jakarta.validation.constraints.NotBlank;
import jakarta.validation.constraints.NotNull;
import lombok.Data;

import java.math.BigDecimal;
import java.util.ArrayList;
import java.util.List;

@Data
public class QuestionRequest {
    @NotBlank(message = "题号不能为空")
    private String questionNo;
    @NotBlank(message = "题干不能为空")
    private String questionText;
    @NotNull(message = "满分不能为空")
    @DecimalMin(value = "0.0", message = "满分不能小于 0")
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
