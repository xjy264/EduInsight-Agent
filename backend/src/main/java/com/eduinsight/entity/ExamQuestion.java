package com.eduinsight.entity;

import com.baomidou.mybatisplus.annotation.IdType;
import com.baomidou.mybatisplus.annotation.TableId;
import com.baomidou.mybatisplus.annotation.TableName;
import lombok.Data;

import java.math.BigDecimal;
import java.time.LocalDateTime;

@Data
@TableName("exam_question")
public class ExamQuestion {
    @TableId(type = IdType.AUTO)
    private Long id;
    private Long examId;
    private String questionNo;
    private String questionText;
    private BigDecimal fullScore;
    private String questionType;
    private String mainKnowledgePoint;
    private String secondaryKnowledgePoints;
    private String abilityDimensions;
    private String difficulty;
    private BigDecimal aiConfidence;
    private String aiReason;
    private Boolean teacherConfirmed;
    private LocalDateTime createdAt;
    private LocalDateTime updatedAt;
}
